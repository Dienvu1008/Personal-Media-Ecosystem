//! Append-only audit log with a hash chain (schema 1.1, decision H13).
//!
//! The interface offers append and read only. Triggers refuse update and delete. Each event stores
//! the hash of the previous event and a hash over its own fields, so an edit, deletion or
//! reordering that does not recompute the whole chain is detected by `verify`. A person with write
//! access to the file can recompute the chain, so this is detection, not tamper-proofing.

use crate::Result;
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

pub(crate) const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub seq: u64,
    pub at: String,
    pub kind: String,
    pub subject: String,
    pub detail: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditSummary {
    pub events: u64,
    /// Hash of the newest event, or the genesis value for an empty log.
    pub head_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditProblem {
    /// `seq` does not follow the previous event.
    SequenceGap { expected: u64, found: u64 },
    /// `prev_hash` does not equal the previous event's hash.
    BrokenLink { seq: u64 },
    /// The stored hash differs from the hash of the event's fields.
    BadHash { seq: u64 },
}

fn field(h: &mut Sha256, s: &str) {
    // Length-prefixed so that field boundaries cannot be shifted.
    h.update((s.len() as u64).to_be_bytes());
    h.update(s.as_bytes());
}

fn event_hash(prev: &str, seq: u64, at: &str, kind: &str, subject: &str, detail: &str) -> String {
    let mut h = Sha256::new();
    field(&mut h, prev);
    field(&mut h, &seq.to_string());
    field(&mut h, at);
    field(&mut h, kind);
    field(&mut h, subject);
    field(&mut h, detail);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Appends one event inside the caller's transaction and returns its sequence number.
pub(crate) fn append(conn: &Connection, kind: &str, subject: &str, detail: &str) -> Result<u64> {
    let last: Option<(i64, String)> = conn
        .query_row(
            "SELECT seq, hash FROM audit_event ORDER BY seq DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let (seq, prev) = match last {
        Some((s, h)) => (s as u64 + 1, h),
        None => (1, GENESIS.to_string()),
    };
    let at: String = conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |r| {
        r.get(0)
    })?;
    let hash = event_hash(&prev, seq, &at, kind, subject, detail);
    conn.execute(
        "INSERT INTO audit_event(seq, at, kind, subject, detail, prev_hash, hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![seq as i64, at, kind, subject, detail, prev, hash],
    )?;
    Ok(seq)
}

pub(crate) fn verify(conn: &Connection) -> Result<(AuditSummary, Vec<AuditProblem>)> {
    let mut stmt = conn.prepare(
        "SELECT seq, at, kind, subject, detail, prev_hash, hash FROM audit_event ORDER BY seq",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)? as u64,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, String>(5)?,
            r.get::<_, String>(6)?,
        ))
    })?;
    let (mut problems, mut events) = (Vec::new(), 0u64);
    let (mut prev_hash, mut prev_seq) = (GENESIS.to_string(), 0u64);
    for row in rows {
        let (seq, at, kind, subject, detail, stored_prev, hash) = row?;
        if seq != prev_seq + 1 {
            problems.push(AuditProblem::SequenceGap {
                expected: prev_seq + 1,
                found: seq,
            });
        }
        if stored_prev != prev_hash {
            problems.push(AuditProblem::BrokenLink { seq });
        }
        if hash != event_hash(&stored_prev, seq, &at, &kind, &subject, &detail) {
            problems.push(AuditProblem::BadHash { seq });
        }
        prev_hash = hash;
        prev_seq = seq;
        events += 1;
    }
    Ok((
        AuditSummary {
            events,
            head_hash: prev_hash,
        },
        problems,
    ))
}

pub(crate) fn list(conn: &Connection, after_seq: u64, limit: u32) -> Result<Vec<AuditRecord>> {
    let mut stmt = conn.prepare(
        "SELECT seq, at, kind, subject, detail, hash FROM audit_event
         WHERE seq > ?1 ORDER BY seq LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![after_seq as i64, limit], |r| {
        Ok(AuditRecord {
            seq: r.get::<_, i64>(0)? as u64,
            at: r.get(1)?,
            kind: r.get(2)?,
            subject: r.get(3)?,
            detail: r.get(4)?,
            hash: r.get(5)?,
        })
    })?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

/// Minimal JSON string escaping for audit details built by this crate and its callers.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
