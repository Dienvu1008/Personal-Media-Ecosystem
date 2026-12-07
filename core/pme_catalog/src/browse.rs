//! Read-only queries for the browse read models (task 25.I, decisions I1 to I4 and I8 to I10).
//! Every query here only reads. The eligibility rule of INV-005 is part of the SQL, so a caller
//! cannot forget it.

use crate::{ContentHash, Error, MetadataStatus, Result, Role, Tier, TimeSource};
use rusqlite::{Connection, OptionalExtension, params};

/// Upper bound for one page.
pub const MAX_PAGE: u32 = 500;

/// Position after the last row of a page: (sort key, asset id). Opaque to callers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    key: String,
    asset_id: String,
}

impl Cursor {
    /// Text form handed to a UI and back.
    pub fn encode(&self) -> String {
        let hex: String = self.key.bytes().map(|b| format!("{b:02x}")).collect();
        format!("c1.{hex}.{}", self.asset_id)
    }

    pub fn decode(s: &str) -> Result<Cursor> {
        let bad = || Error::Invalid("malformed cursor");
        let rest = s.strip_prefix("c1.").ok_or_else(bad)?;
        let (hex, asset_id) = rest.split_once('.').ok_or_else(bad)?;
        if hex.len() % 2 != 0 || hex.len() > 256 || asset_id.is_empty() || asset_id.len() > 64 {
            return Err(bad());
        }
        if !asset_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(bad());
        }
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
            .collect::<std::result::Result<Vec<u8>, _>>()
            .map_err(|_| bad())?;
        let key = String::from_utf8(bytes).map_err(|_| bad())?;
        Ok(Cursor {
            key,
            asset_id: asset_id.to_string(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowseRow {
    pub asset_id: String,
    /// The current revision (the highest number). File name, hash, size and metadata are its own.
    pub revision_id: String,
    /// Number of revisions, the Original included.
    pub revisions: u32,
    pub role: Role,
    pub original_name: String,
    pub content_hash: ContentHash,
    pub size: u64,
    /// Capture time and where it came from. `None` when unknown.
    pub captured: Option<(String, TimeSource)>,
    pub metadata_status: Option<MetadataStatus>,
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowsePage {
    pub rows: Vec<BrowseRow>,
    /// `None` when this is the last page.
    pub next: Option<Cursor>,
}

/// Which roles a listing shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listing {
    /// Photos and videos (decision I4).
    Timeline,
    /// Sidecars, which are not timeline items but stay reachable.
    OtherFiles,
}

impl Listing {
    fn roles_sql(self) -> &'static str {
        match self {
            Listing::Timeline => "('still', 'motion', 'raw', 'jpeg', 'video')",
            Listing::OtherFiles => "('sidecar')",
        }
    }
}

fn bad_value() -> Error {
    Error::NotACatalog
}

fn page_sql(listing: Listing) -> String {
    // `listing.roles_sql()` is one of two constants, never caller text.
    format!(
        "SELECT r.asset_id, hr.revision_id, c.role, c.original_name, c.content_hash, o.size,
                r.captured_at, r.captured_at_source, m.status, m.duration_ms, m.width, m.height,
                ifnull(r.captured_at, '') AS k, hr.revision_number
         FROM media_revision r
         JOIN media_asset a ON a.asset_id = r.asset_id
         -- The current revision (highest number) supplies the file shown; the Original (r)
         -- supplies the capture time and the order (decision V7).
         JOIN media_revision hr ON hr.asset_id = r.asset_id
              AND hr.revision_number =
                  (SELECT MAX(x.revision_number) FROM media_revision x WHERE x.asset_id = r.asset_id)
         JOIN media_component c ON c.revision_id = hr.revision_id AND c.component_id = 1
         JOIN stored_object o ON o.content_hash = c.content_hash
         LEFT JOIN revision_metadata m ON m.revision_id = hr.revision_id
         WHERE r.is_original = 1
           AND a.privacy_class = 'Normal'
           AND a.lifecycle_state = 'Active'
           AND c.role IN {}
           AND (?1 IS NULL OR (ifnull(r.captured_at, ''), r.asset_id) < (?1, ?2))
         ORDER BY ifnull(r.captured_at, '') DESC, r.asset_id DESC
         LIMIT ?3",
        listing.roles_sql()
    )
}

/// The query plan of a browse page, for the test that checks the timeline index is used.
#[doc(hidden)]
pub(crate) fn page_plan(conn: &Connection, listing: Listing) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {}", page_sql(listing)))?;
    let rows = stmt.query_map(params!["2020", "x", 10], |r| r.get::<_, String>(3))?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub(crate) fn page(
    conn: &Connection,
    listing: Listing,
    after: Option<&Cursor>,
    limit: u32,
) -> Result<BrowsePage> {
    if limit == 0 || limit > MAX_PAGE {
        return Err(Error::Invalid("page size must be between 1 and 500"));
    }
    let sql = page_sql(listing);
    let mut stmt = conn.prepare_cached(&sql)?;
    let (k, id) = match after {
        Some(c) => (Some(c.key.as_str()), Some(c.asset_id.as_str())),
        None => (None, None),
    };
    // One extra row tells whether another page exists.
    let rows = stmt.query_map(params![k, id, limit as i64 + 1], |r| {
        Ok((
            (
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?,
            ),
            (
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<String>>(7)?,
                r.get::<_, Option<String>>(8)?,
                r.get::<_, Option<i64>>(9)?,
                r.get::<_, Option<i64>>(10)?,
                r.get::<_, Option<i64>>(11)?,
            ),
            (r.get::<_, String>(12)?, r.get::<_, i64>(13)?),
        ))
    })?;
    let mut out = Vec::new();
    let mut keys = Vec::new();
    for row in rows {
        let (
            (asset_id, revision_id, role, name, hash, size),
            (at, src, status, d, w, h),
            (key, revs),
        ) = row?;
        let captured = match (at, src) {
            (Some(t), Some(s)) => Some((t, TimeSource::parse(&s).ok_or_else(bad_value)?)),
            _ => None,
        };
        out.push(BrowseRow {
            asset_id,
            revision_id,
            revisions: revs as u32,
            role: Role::parse(&role).ok_or_else(bad_value)?,
            original_name: name,
            content_hash: ContentHash::parse(&hash)?,
            size: size as u64,
            captured,
            metadata_status: status
                .map(|s| MetadataStatus::parse(&s).ok_or_else(bad_value))
                .transpose()?,
            duration_ms: d.map(|x| x as u64),
            width: w.map(|x| x as u32),
            height: h.map(|x| x as u32),
        });
        keys.push(key);
    }
    let next = if out.len() > limit as usize {
        out.truncate(limit as usize);
        let last = out.last().expect("limit >= 1");
        Some(Cursor {
            key: keys[limit as usize - 1].clone(),
            asset_id: last.asset_id.clone(),
        })
    } else {
        None
    };
    Ok(BrowsePage { rows: out, next })
}

/// Facts for the posture display, all counted at request time (decisions I8 to I10).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LibraryFacts {
    /// Photos and videos in the timeline.
    pub timeline_assets: u64,
    /// Sidecars, listed under other files.
    pub other_files: u64,
    /// Assets excluded from ordinary browsing (Hidden, Vault, or not Active).
    pub not_shown: u64,
    pub stored_objects: u64,
    pub stored_bytes: u64,
    /// (status, count) for every metadata status present.
    pub metadata: Vec<(MetadataStatus, u64)>,
    /// (tier, assets, assets whose objects have at least the tier's minimum of HEALTHY Replicas).
    pub tiers: Vec<(Tier, u64, u64)>,
    /// Assets with no HEALTHY Replica of their Original.
    pub without_verified_copy: u64,
    pub oldest_verification: Option<String>,
    pub newest_verification: Option<String>,
    /// Time and detail of the latest `reconcile.report` audit event.
    pub last_reconcile: Option<(String, String)>,
}

/// Minimum number of verified Replicas per tier (storage-architecture.md section 6.2, row 1).
pub fn minimum_replicas(t: Tier) -> u64 {
    match t {
        Tier::Standard => 1,
        Tier::Important => 2,
        Tier::Critical => 3,
    }
}

pub(crate) fn facts(conn: &Connection) -> Result<LibraryFacts> {
    let one = |sql: &str| -> Result<i64> { Ok(conn.query_row(sql, [], |r| r.get(0))?) };
    let eligible = "a.privacy_class = 'Normal' AND a.lifecycle_state = 'Active'";
    let base = "FROM media_asset a
         JOIN media_revision r ON r.asset_id = a.asset_id AND r.is_original = 1
         JOIN media_component c ON c.revision_id = r.revision_id AND c.component_id = 1";
    let mut f = LibraryFacts {
        timeline_assets: one(&format!(
            "SELECT COUNT(*) {base} WHERE {eligible} AND c.role <> 'sidecar'"
        ))? as u64,
        other_files: one(&format!(
            "SELECT COUNT(*) {base} WHERE {eligible} AND c.role = 'sidecar'"
        ))? as u64,
        not_shown: one(&format!(
            "SELECT COUNT(*) FROM media_asset a WHERE NOT ({eligible})"
        ))? as u64,
        stored_objects: one("SELECT COUNT(*) FROM stored_object")? as u64,
        stored_bytes: one("SELECT ifnull(SUM(size), 0) FROM stored_object")? as u64,
        ..Default::default()
    };
    let mut stmt = conn.prepare(
        "SELECT status, COUNT(*) FROM revision_metadata GROUP BY status ORDER BY status",
    )?;
    for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (s, n) = row?;
        f.metadata
            .push((MetadataStatus::parse(&s).ok_or_else(bad_value)?, n as u64));
    }
    // Verified copies of each asset's Original object.
    let mut stmt = conn.prepare(&format!(
        "SELECT a.protection_tier,
                (SELECT COUNT(*) FROM replica p
                  WHERE p.content_hash = c.content_hash AND p.state = 'HEALTHY') AS healthy
         {base}"
    ))?;
    let mut per_tier: Vec<(Tier, u64, u64)> = Tier::ALL.iter().map(|t| (*t, 0, 0)).collect();
    for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (tier, healthy) = row?;
        let tier = Tier::parse(&tier).ok_or_else(bad_value)?;
        let slot = per_tier
            .iter_mut()
            .find(|x| x.0 == tier)
            .expect("all tiers");
        slot.1 += 1;
        if healthy as u64 >= minimum_replicas(tier) {
            slot.2 += 1;
        }
        if healthy == 0 {
            f.without_verified_copy += 1;
        }
    }
    f.tiers = per_tier.into_iter().filter(|x| x.1 > 0).collect();
    let (oldest, newest): (Option<String>, Option<String>) = conn.query_row(
        "SELECT MIN(last_verified_at), MAX(last_verified_at) FROM replica WHERE state = 'HEALTHY'",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    f.oldest_verification = oldest;
    f.newest_verification = newest;
    f.last_reconcile = conn
        .query_row(
            "SELECT at, detail FROM audit_event WHERE kind = 'reconcile.report'
             ORDER BY seq DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    Ok(f)
}
