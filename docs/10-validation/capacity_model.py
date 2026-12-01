#!/usr/bin/env python3
"""Capacity_Model for the Personal Media Ecosystem (Requirement 17).

Documentation artifact only (Requirements 17.6, 23.1, 23.4, Assumption A-CM01).
Python standard library only. No input files, no randomness, no clock, no
network: two runs print byte-identical output.

Usage:
    python capacity_model.py                      print every generated section
    python capacity_model.py --section NAME       print one section
    python capacity_model.py --update-doc PATH    rewrite the generated blocks in PATH
    python capacity_model.py --check-doc PATH     exit 1 if PATH differs from the model

Sections: inputs, results, assumptions.
Generated blocks in the document are delimited by
    <!-- BEGIN GENERATED: NAME --> ... <!-- END GENERATED: NAME -->

Units: decimal. 1 MB = 1e6 bytes, 1 GB = 1e9, 1 TB = 1e12. 1 Mbps = 1e6 bit/s.
Case convention: "low" is the optimistic case (smaller sizes, shorter times),
"high" is the pessimistic case (larger sizes, longer times), "base" is the
planning value. Each input lists its value for each case, so a throughput
input has its largest value in the "low" case.

Formula identifiers F-01 .. F-23 in comments match section 6 of
capacity-performance-model.md.
"""

import re
import sys

CASES = ("low", "base", "high")
MB = 1e6
GB = 1e9
TB = 1e12
DAY = 86400.0
HOUR = 3600.0

# --------------------------------------------------------------------------
# Library_Scenarios (Requirement 17.1). nodes: Assumption A-CM13.
# --------------------------------------------------------------------------
SCENARIOS = (
    {"name": "Small", "photos": 10_000, "videos": 500, "nodes": 3},
    {"name": "Medium", "photos": 50_000, "videos": 2_000, "nodes": 3},
    {"name": "Large", "photos": 200_000, "videos": 10_000, "nodes": 3},
    {"name": "Very Large", "photos": 1_000_000, "videos": 50_000, "nodes": 4},
)

# --------------------------------------------------------------------------
# Estimated inputs: key -> (description, unit, low, base, high, assumption).
# --------------------------------------------------------------------------
INPUTS = (
    ("photo_mb", "Average photo Original size", "MB", 3, 5, 8, "A-CM02"),
    ("video_mb", "Average video Original size", "MB", 150, 400, 1000, "A-CM03"),
    ("derived_frac", "Derived content (thumbnails, previews, proxies) as a fraction of Original bytes", "ratio", 0.03, 0.06, 0.12, "A-CM04"),
    ("derived_copies", "Copies of derived content kept (one per serving node, never backed up)", "copies", 1, 1, 2, "A-CM05"),
    ("catalog_kb", "Catalog rows per asset (metadata, revisions, Replica records)", "KB", 4, 8, 16, "A-CM06"),
    ("index_overhead", "Search and query index overhead on Catalog rows", "ratio", 0.3, 0.5, 1.0, "A-CM06"),
    ("ai_kb", "AI derived data per analysed image or video key frame (embeddings, labels, face data)", "KB", 3, 6, 12, "A-CM07"),
    ("video_frames", "Key frames analysed per video", "frames", 20, 60, 150, "A-CM08"),
    ("versioning_frac", "Prior revisions and deleted content retained in backup history, as a fraction of Original bytes", "ratio", 0.01, 0.03, 0.08, "A-CM09"),
    ("backup_copies", "Independent Backup_Repository copies", "copies", 1, 1, 2, "A-CM10"),
    ("snapshots", "Catalog snapshots retained in the Backup_Repository", "snapshots", 14, 30, 60, "A-CM11"),
    ("snapshot_delta", "Size of each retained Catalog snapshot after the first, as a fraction of the Catalog", "ratio", 0.05, 0.10, 0.20, "A-CM11"),
    ("share_std", "Share of Original bytes in the Standard tier", "ratio", 0.90, 0.80, 0.60, "A-CM12"),
    ("share_imp", "Share of Original bytes in the Important tier", "ratio", 0.08, 0.15, 0.25, "A-CM12"),
    ("share_crit", "Share of Original bytes in the Critical tier", "ratio", 0.02, 0.05, 0.15, "A-CM12"),
    ("disk_redundancy", "Raw capacity per usable capacity (disk redundancy inside a node)", "ratio", 1.0, 1.25, 2.0, "A-CM14"),
    ("eta_net", "Wired network efficiency (protocol overhead, contention)", "ratio", 0.94, 0.85, 0.65, "A-CM15"),
    ("eta_disk", "Disk efficiency against the nominal sequential rate (fragmentation, concurrent load)", "ratio", 1.0, 0.8, 0.5, "A-CM16"),
    ("wifi_mbps", "Typical Wi-Fi application throughput", "Mbps", 300, 150, 60, "A-CM17"),
    ("wan_up_mbps", "Typical WAN uplink throughput", "Mbps", 100, 40, 10, "A-CM18"),
    ("wan_down_mbps", "Typical WAN downlink throughput", "Mbps", 500, 200, 50, "A-CM18"),
    ("repair_share", "Share of the bottleneck rate that repair and rebuild receive", "ratio", 0.9, 0.7, 0.5, "A-CM19"),
    ("scrub_run_frac", "Share of the day in which scrub may run (quiet hours, power, thermal)", "ratio", 1.0, 0.67, 0.33, "A-CM20"),
    ("replace_lead_h", "Time until a replacement node is ready when too few nodes remain for a tier's Replica count", "hours", 4, 72, 336, "A-CM22"),
    ("operator_h", "Operator response time for a manual promotion", "hours", 1, 8, 24, "A-CM23"),
    ("reconcile_ms", "Catalog reconciliation time per asset during restore", "ms", 1, 2, 5, "A-CM24"),
    ("ai_speed", "Multiplier on the AI throughput of a hardware tier", "ratio", 1.5, 1.0, 0.5, "A-CM25"),
    ("ai_duty", "Share of wall-clock time in which AI jobs may run (scheduler, power, thermal)", "ratio", 0.8, 0.5, 0.25, "A-CM26"),
    ("burst_photos", "Photos in one Device import burst", "photos", 200, 500, 1500, "A-CM27"),
    ("burst_videos", "Videos in one Device import burst", "videos", 5, 20, 60, "A-CM27"),
)

# --------------------------------------------------------------------------
# Constants taken from other Blueprint documents (not varied by case).
# key -> (description, unit, value, source assumption, source document)
# --------------------------------------------------------------------------
CONSTANTS = (
    ("repl_std", "Verified Replica target, Standard", "Replicas", 2, "A-101", "storage-architecture.md section 6.2 row 1"),
    ("repl_imp", "Verified Replica target, Important", "Replicas", 3, "A-101", "storage-architecture.md section 6.2 row 1"),
    ("repl_crit", "Verified Replica target, Critical", "Replicas", 3, "A-101", "storage-architecture.md section 6.2 row 1"),
    ("min_std", "Verified Replica minimum, Standard", "Replicas", 1, "A-101", "storage-architecture.md section 6.2 row 1"),
    ("min_imp", "Verified Replica minimum, Important", "Replicas", 2, "A-101", "storage-architecture.md section 6.2 row 1"),
    ("min_crit", "Verified Replica minimum, Critical", "Replicas", 3, "A-101", "storage-architecture.md section 6.2 row 1"),
    ("scrub_days_std", "Full checksum read cadence, Standard", "days", 90, "A-112", "storage-architecture.md section 6.2 row 12"),
    ("scrub_days_imp", "Full checksum read cadence, Important", "days", 30, "A-112", "storage-architecture.md section 6.2 row 12"),
    ("scrub_days_crit", "Full checksum read cadence, Critical", "days", 14, "A-112", "storage-architecture.md section 6.2 row 12"),
    ("scrub_cap_idle", "Scrub read rate cap, no foreground load", "share of sequential rate", 0.25, "A-135", "replication-integrity-health.md section 5.5"),
    ("scrub_cap_busy", "Scrub read rate cap, foreground load active", "share of sequential rate", 0.05, "A-135", "replication-integrity-health.md section 5.5"),
    ("min_free", "Free fraction required for a Healthy capacity status", "ratio", 0.20, "A-140", "replication-integrity-health.md section 10.4"),
    ("reserve_frac", "Default repair reserve (this model computes a sized value)", "ratio", 0.05, "A-142", "replication-integrity-health.md section 10.4"),
    ("grace_h", "Offline grace before re-placement starts", "hours", 4, "A-137", "replication-integrity-health.md section 8.1"),
    ("detect_s", "Detection time before a node is considered lost", "seconds", 30, "A-F01", "failover.md section 14"),
    ("lease_s", "Lease duration L", "seconds", 60, "A-F03", "failover.md section 8.2"),
    ("skew_s", "Clock-skew bound E", "seconds", 5, "A-F04", "failover.md section 8.2"),
    ("rpo_std_h", "RPO, Standard", "hours", 24, "A-115", "storage-architecture.md section 6.2 row 15"),
    ("rpo_imp_h", "RPO, Important", "hours", 4, "A-115", "storage-architecture.md section 6.2 row 15"),
    ("rpo_crit_h", "RPO, Critical", "hours", 1, "A-115", "storage-architecture.md section 6.2 row 15"),
    ("rto_std_h", "RTO, Standard", "hours", 168, "A-116", "storage-architecture.md section 6.2 row 16"),
    ("rto_imp_h", "RTO, Important", "hours", 48, "A-116", "storage-architecture.md section 6.2 row 16"),
    ("rto_crit_h", "RTO, Critical", "hours", 24, "A-116", "storage-architecture.md section 6.2 row 16"),
    ("ai_limit_days", "Advisory limit for the initial AI pass (criterion C4)", "days", 30, "A-CM29", "this document"),
)
K = {c[0]: c[3] for c in CONSTANTS}

# --------------------------------------------------------------------------
# Hardware tiers (A-CM28). Disk rate: nominal sequential read of the data
# volume. crypto: authenticated-encryption throughput. ai_pps: images per
# second for the T-LABEL, T-EMBED, T-FACE bundle (A-A01). max_raw_tb: largest
# raw capacity per node.
# --------------------------------------------------------------------------
TIERS = (
    {"id": "HT-1", "name": "Single-board computer with one USB disk", "disk": 100, "nic": 1.0, "crypto": 150, "ai_pps": 0.1, "max_raw_tb": 8},
    {"id": "HT-2", "name": "Mini PC with one or two internal or USB disks", "disk": 150, "nic": 2.5, "crypto": 1500, "ai_pps": 0.8, "max_raw_tb": 24},
    {"id": "HT-3", "name": "Consumer NAS, 2 to 4 bays, mirror or single parity", "disk": 250, "nic": 2.5, "crypto": 1000, "ai_pps": 0.5, "max_raw_tb": 48},
    {"id": "HT-4", "name": "Prosumer NAS or small server, 6 to 8 bays", "disk": 500, "nic": 10.0, "crypto": 2000, "ai_pps": 2.0, "max_raw_tb": 160},
    {"id": "HT-5", "name": "Server or workstation with NVMe storage and a GPU", "disk": 2000, "nic": 10.0, "crypto": 4000, "ai_pps": 20.0, "max_raw_tb": 320},
)

# Wired link speeds of Requirement 17.3, in Mbps.
WIRED_LINKS = (("100 Mbps", 100), ("1 Gbps", 1000), ("2.5 Gbps", 2500), ("10 Gbps", 10000))

# --------------------------------------------------------------------------
# Assumptions introduced by this document. id -> (statement, confidence).
# --------------------------------------------------------------------------
ASSUMPTIONS = (
    ("A-CM01", "The Capacity_Model is a Python script that uses only the standard library, not a spreadsheet. A script has no hidden cell state, is diffable in version control and prints the same output on every run. Allowed as a documentation artifact by Requirements 17.6 and 23.1.", "High"),
    ("A-CM02", "Average photo Original is 3, 5 and 8 MB (low, base, high). A mix of JPEG and HEIC with some RAW files.", "Low"),
    ("A-CM03", "Average video Original is 150, 400 and 1000 MB.", "Low"),
    ("A-CM04", "Derived content is 3%, 6% and 12% of Original bytes.", "Low"),
    ("A-CM05", "Derived content is regenerable, so it is held once per serving node (once at the Hub in the low and base cases, twice in the high case), is not replicated by the Replica rules and is not backed up.", "Low"),
    ("A-CM06", "A Catalog asset costs 4, 8 and 16 KB, and indexes add 30%, 50% and 100%.", "Low"),
    ("A-CM07", "AI derived data costs 3, 6 and 12 KB per analysed image or video key frame.", "Low"),
    ("A-CM08", "A video is analysed through 20, 60 and 150 key frames.", "Low"),
    ("A-CM09", "Prior revisions and deleted content kept in backup history add 1%, 3% and 8% of Original bytes.", "Low"),
    ("A-CM10", "One independent Backup_Repository copy in the low and base cases (A-103) and two in the high case (an off-site copy, A-106).", "Medium"),
    ("A-CM11", "Backup keeps 14, 30 and 60 Catalog snapshots. The first is a full copy and each later one adds 5%, 10% or 20% of the Catalog.", "Low"),
    ("A-CM12", "Original bytes split across Standard, Important and Critical as 90/8/2, 80/15/5 and 60/25/15 percent.", "Low"),
    ("A-CM13", "Reference topology: 3 Storage_Nodes for Small, Medium and Large and 4 for Very Large, one Hub among them, one data volume per node, all nodes on the same hardware tier, Replicas of each tier spread evenly over the nodes, the Catalog replicated to every node, derived content held on the Hub, and one separate Backup_Repository device.", "Low"),
    ("A-CM14", "Disk redundancy inside a node needs 1.0, 1.25 and 2.0 raw bytes per usable byte (none, single parity, mirror).", "Low"),
    ("A-CM15", "Wired links deliver 94%, 85% and 65% of the nominal rate.", "Low"),
    ("A-CM16", "Disks deliver 100%, 80% and 50% of the nominal sequential rate in practice.", "Low"),
    ("A-CM17", "Typical Wi-Fi application throughput is 300, 150 and 60 Mbps.", "Low"),
    ("A-CM18", "Typical WAN throughput is 100, 40 and 10 Mbps up and 500, 200 and 50 Mbps down.", "Low"),
    ("A-CM19", "Repair and rebuild get 90%, 70% and 50% of the bottleneck rate. Repair takes bandwidth before scrub (replication-integrity-health.md section 8.4), and foreground work takes the rest.", "Low"),
    ("A-CM20", "Scrub may run for 100%, 67% and 33% of the day.", "Low"),
    ("A-CM21", "After a node loss the verified count drops at once, so Time_At_Risk starts at the loss. Re-placement starts after the offline grace (A-137) or the detection time (A-F01), whichever is longer. A lost node is treated as permanently lost.", "Low"),
    ("A-CM22", "A replacement node is ready after 4 hours (spare on hand), 72 hours or 336 hours. It matters only when the remaining nodes cannot hold the Replica count of a tier.", "Low"),
    ("A-CM23", "A manual promotion needs 1, 8 or 24 hours until an operator acts.", "Low"),
    ("A-CM24", "Catalog reconciliation during restore costs 1, 2 and 5 ms per asset.", "Low"),
    ("A-CM25", "AI speed is 1.5, 1.0 and 0.5 times the throughput of the hardware tier.", "Low"),
    ("A-CM26", "AI jobs run for 80%, 50% and 25% of wall-clock time. This follows the starting values of A-A04 in spirit and is replaced by the scheduler Policy.", "Low"),
    ("A-CM27", "One Device import burst is 200 photos and 5 videos, 500 and 20, or 1500 and 60.", "Low"),
    ("A-CM28", "The hardware tiers HT-1 to HT-5 of section 4.2 have the stated nominal rates and capacities.", "Low"),
    ("A-CM29", "A tier supports a scenario when all of C1 to C3 hold: C1 the largest node and the repository fit the raw capacity of the tier, C2 scrub meets the cadences of A-112 under the cap of A-135, C3 restore from a local repository meets the RTO of A-116 for each tier subset. C4, the initial AI pass inside 30 days, is advisory.", "Low"),
    ("A-CM30", "Bottleneck model: one stream per transfer, rate = the minimum of link, disk and encryption rate, no parallel streams. The Hub is the single source for initial replication. These choices overstate times when parallelism exists.", "Low"),
)
ASSUMPTION_CONF = dict((a[0], a[2]) for a in ASSUMPTIONS)
ASSUMPTION_CONF.update({
    "A-101": "Medium", "A-103": "Medium", "A-112": "Low", "A-115": "Low", "A-116": "Low",
    "A-135": "Low", "A-137": "Low", "A-140": "Low", "A-142": "Low",
    "A-F01": "Low", "A-F03": "Medium", "A-F04": "Medium",
})


def case_params(idx):
    """Return the input values of one case as a dict (index 0 low, 1 base, 2 high)."""
    p = dict((i[0], i[3 + idx]) for i in INPUTS)
    p.update(K)
    return p


PARAMS = dict((c, case_params(i)) for i, c in enumerate(CASES))


# --------------------------------------------------------------------------
# Formatting helpers
# --------------------------------------------------------------------------
def fmt_bytes(b):
    if b >= TB:
        return "%.2f TB" % (b / TB)
    if b >= GB:
        return "%.1f GB" % (b / GB)
    return "%.1f MB" % (b / MB)


def fmt_time(s):
    if s < 120:
        return "%.0f s" % s
    if s < 2 * HOUR:
        return "%.1f min" % (s / 60.0)
    if s < 48 * HOUR:
        return "%.1f h" % (s / HOUR)
    return "%.1f d" % (s / DAY)


def fmt_num(v):
    if isinstance(v, int):
        return "{:,}".format(v)
    return ("%g" % v)


def triple(fn, values):
    return " / ".join(fn(v) for v in values)


def table(header, rows):
    out = ["| " + " | ".join(header) + " |", "|" + "---|" * len(header)]
    for r in rows:
        out.append("| " + " | ".join(str(c) for c in r) + " |")
    return out


# --------------------------------------------------------------------------
# Model
# --------------------------------------------------------------------------
def storage(scn, p):
    """Storage use (Requirement 17.2). F-01 to F-09."""
    photos, videos, n = scn["photos"], scn["videos"], scn["nodes"]
    assets = photos + videos
    orig = photos * p["photo_mb"] * MB + videos * p["video_mb"] * MB            # F-01
    derived = orig * p["derived_frac"]                                          # F-02
    db_catalog = assets * p["catalog_kb"] * 1e3 * (1 + p["index_overhead"])     # F-03
    db_ai = (photos + videos * p["video_frames"]) * p["ai_kb"] * 1e3            # F-03
    db = db_catalog + db_ai
    rbar = (p["share_std"] * p["repl_std"] + p["share_imp"] * p["repl_imp"]
            + p["share_crit"] * p["repl_crit"])                                 # F-04
    live_orig = orig * rbar
    live_db = db * n
    live_derived = derived * p["derived_copies"]
    repl_overhead = orig * (rbar - 1) + db * (n - 1) + derived * (p["derived_copies"] - 1)  # F-05
    snap_factor = 1 + (p["snapshots"] - 1) * p["snapshot_delta"]                # F-06
    backup_orig = orig * p["backup_copies"]
    backup_db = db * snap_factor * p["backup_copies"]
    versioning = orig * p["versioning_frac"] * p["backup_copies"]               # F-07
    backup_total = backup_orig + backup_db + versioning
    live_total = live_orig + live_db + live_derived
    node_repl = orig * rbar / n                                                 # Replica bytes per node
    absorb = node_repl / (n - 1)                                                # F-08 rebuild headroom per survivor
    free = 1 - p["min_free"]
    prov_other = (node_repl + db + absorb) / free                               # F-09
    prov_hub = (node_repl + db + derived + absorb) / free
    prov_backup = (backup_total / p["backup_copies"]) / free
    usable = prov_hub + (n - 1) * prov_other + prov_backup * p["backup_copies"]
    raw = usable * p["disk_redundancy"]
    return {
        "assets": assets, "orig": orig, "derived": derived, "db": db,
        "db_catalog": db_catalog, "db_ai": db_ai, "rbar": rbar,
        "repl_overhead": repl_overhead, "live_total": live_total,
        "backup_orig": backup_orig, "backup_db": backup_db, "versioning": versioning,
        "backup_total": backup_total, "stored": live_total + backup_total,
        "node_repl": node_repl, "absorb": absorb,
        "reserve_needed_frac": absorb / prov_other,
        "prov_hub": prov_hub, "prov_other": prov_other, "prov_backup": prov_backup,
        "usable": usable, "raw": raw,
        "hub_raw": prov_hub * p["disk_redundancy"],
        "backup_raw": prov_backup * p["disk_redundancy"],
        "efficiency": orig / raw,
    }


def rates(tier, p):
    """Effective byte rates of a hardware tier in one case. F-10."""
    net = tier["nic"] * 1e9 / 8.0 * p["eta_net"]
    disk = tier["disk"] * MB * p["eta_disk"]
    crypto = tier["crypto"] * MB
    return {"net": net, "disk": disk, "crypto": crypto, "copy": min(net, disk, crypto)}


def transfer(bytes_, mbps):
    """Transfer time at an application rate in Mbps. F-11."""
    return bytes_ / (mbps * 1e6 / 8.0)


def operations(scn, p, tier):
    """Time figures (Requirement 17.4). F-12 to F-23."""
    st = storage(scn, p)
    n, photos, videos = scn["nodes"], scn["photos"], scn["videos"]
    r = rates(tier, p)
    out = {"st": st, "rates": r}
    orig, db = st["orig"], st["db"]

    # F-12 initial replication: the Hub sends every extra Replica and Catalog copy.
    out["init_repl"] = (orig * (st["rbar"] - 1) + db * (n - 1)) / r["copy"]
    # F-13 initial backup: first full copy of Originals and Catalog to each repository.
    out["init_backup"] = (orig + db) * p["backup_copies"] / r["copy"]

    # F-14 rebuild after loss of one node. Bytes lost per tier on that node.
    crit_b = orig * p["share_crit"] * p["repl_crit"] / n
    imp_b = orig * p["share_imp"] * p["repl_imp"] / n
    std_b = orig * p["share_std"] * p["repl_std"] / n
    rate = r["copy"] * p["repair_share"]
    start = max(p["grace_h"] * HOUR, p["detect_s"])
    lead = p["replace_lead_h"] * HOUR

    def begin(target):
        return max(start, lead) if (n - 1) < target else start

    t_crit = begin(p["repl_crit"]) + (db + crit_b) / rate
    t_imp = max(t_crit, begin(p["repl_imp"])) + imp_b / rate
    t_std = max(t_imp, begin(p["repl_std"])) + std_b / rate
    out["rebuild_bytes"] = crit_b + imp_b + std_b + db
    out["tar_crit"] = t_crit      # Critical falls below its minimum (3) after one loss.
    out["below_target_imp"] = t_imp
    out["rebuild_all"] = t_std
    # Standard and Important stay at or above their minimum after one node loss.
    out["tar_std_imp"] = 0.0
    out["replacement_wait"] = (n - 1) < p["repl_crit"]

    # F-15 scrub of one node (all Replicas plus the Catalog copy).
    node_bytes = st["node_repl"] + db
    cap_idle = r["disk"] * p["scrub_cap_idle"]
    cap_busy = r["disk"] * p["scrub_cap_busy"]
    out["scrub_idle"] = node_bytes / cap_idle / p["scrub_run_frac"]
    out["scrub_busy"] = node_bytes / cap_busy / p["scrub_run_frac"]
    # F-16 required average rate for the tier cadences and utilisation of the cap.
    need = (crit_b + db) / (p["scrub_days_crit"] * DAY) + imp_b / (p["scrub_days_imp"] * DAY) \
        + std_b / (p["scrub_days_std"] * DAY)
    out["scrub_util"] = need / p["scrub_run_frac"] / cap_idle

    # F-17 full restore from a local repository: transfer, checksum pass, reconciliation.
    def restore(sub_bytes, assets_frac, wan=False):
        src = transfer(sub_bytes, p["wan_down_mbps"]) if wan else sub_bytes / min(r["net"], r["disk"], r["crypto"])
        if wan:
            src = max(src, sub_bytes / min(r["disk"], r["crypto"]))
        check = sub_bytes / r["disk"]
        recon = st["assets"] * assets_frac * p["reconcile_ms"] / 1000.0
        return src + check + recon

    out["restore_local"] = restore(orig + db, 1.0)
    out["restore_cloud"] = restore(orig + db, 1.0, wan=True)
    # F-18 priority restore subsets (Critical first, then Important, then Standard).
    out["restore_crit"] = restore(orig * p["share_crit"] + db, p["share_crit"])
    out["restore_crit_imp"] = restore(orig * (p["share_crit"] + p["share_imp"]) + db,
                                      p["share_crit"] + p["share_imp"])

    # F-19 AI processing time.
    images = photos + videos * p["video_frames"]
    out["ai_images"] = images
    out["ai_time"] = images / (tier["ai_pps"] * p["ai_speed"]) / p["ai_duty"]

    # F-20 burst import: Device to Hub over Wi-Fi, then a second Replica over the wired link.
    burst = p["burst_photos"] * p["photo_mb"] * MB + p["burst_videos"] * p["video_mb"] * MB
    out["burst_bytes"] = burst
    out["burst_lag"] = transfer(burst, p["wifi_mbps"]) + burst / r["copy"]

    # F-21 Catalog authority failover write gap.
    out["failover_auto"] = p["lease_s"] + p["skew_s"]
    out["failover_manual"] = p["operator_h"] * HOUR
    return out


def check_support(scn, p, tier):
    """Tier support criteria C1 to C4 (A-CM29). F-22."""
    o = operations(scn, p, tier)
    st = o["st"]
    cap = tier["max_raw_tb"] * TB
    fails = []
    if max(st["hub_raw"], st["backup_raw"]) > cap:
        fails.append("C1")
    if o["scrub_util"] > 1.0:
        fails.append("C2")
    if (o["restore_crit"] > p["rto_crit_h"] * HOUR
            or o["restore_crit_imp"] > p["rto_imp_h"] * HOUR
            or o["restore_local"] > p["rto_std_h"] * HOUR):
        fails.append("C3")
    advisory = o["ai_time"] <= p["ai_limit_days"] * DAY
    return fails, advisory


def reference_tier(scn):
    """Smallest tier that meets C1 to C3 in the high case, else the largest tier. F-23."""
    for t in TIERS:
        if not check_support(scn, PARAMS["high"], t)[0]:
            return t, True
    return TIERS[-1], False


# --------------------------------------------------------------------------
# Section generators
# --------------------------------------------------------------------------
def section_inputs():
    L = []
    L.append("**Estimated inputs** (low, base, high; the low case is optimistic):")
    L.append("")
    rows = []
    for key, desc, unit, lo, ba, hi, a in INPUTS:
        rows.append(["`%s`" % key, desc, unit, fmt_num(lo), fmt_num(ba), fmt_num(hi),
                     "%s (%s)" % (a, ASSUMPTION_CONF[a])])
    L += table(["Input", "Description", "Unit", "Low", "Base", "High", "Assumption (confidence)"], rows)
    L.append("")
    L.append("**Inputs taken from other documents** (the same value in every case):")
    L.append("")
    rows = []
    for key, desc, unit, val, a, src in CONSTANTS:
        rows.append(["`%s`" % key, desc, unit, fmt_num(val), "%s (%s)" % (a, ASSUMPTION_CONF[a]), src])
    L += table(["Input", "Description", "Unit", "Value", "Assumption (confidence)", "Source"], rows)
    L.append("")
    L.append("**Library_Scenarios** (A-CM13, Low):")
    L.append("")
    rows = [[s["name"], fmt_num(s["photos"]), fmt_num(s["videos"]), s["nodes"]] for s in SCENARIOS]
    L += table(["Scenario", "Photos", "Videos", "Storage_Nodes"], rows)
    L.append("")
    L.append("**Hardware tiers** (A-CM28, Low). Disk rate is the nominal sequential read rate of the data volume.")
    L.append("")
    rows = [[t["id"], t["name"], t["disk"], t["nic"], t["crypto"], t["ai_pps"], t["max_raw_tb"]] for t in TIERS]
    L += table(["Tier", "Description", "Disk MB/s", "NIC Gbps", "Encryption MB/s", "AI images/s", "Max raw TB per node"], rows)
    return L


def storage_block(scn):
    L = []
    sts = [storage(scn, PARAMS[c]) for c in CASES]
    rows = []

    def add(label, key, fn=fmt_bytes):
        rows.append([label, triple(fn, [s[key] for s in sts])])

    add("Originals", "orig")
    add("Derived content (one copy)", "derived")
    add("Database (Catalog and AI data)", "db")
    rows.append(["Weighted Replica count (F-04)", triple(lambda v: "%.2f" % v, [s["rbar"] for s in sts])])
    add("Replication overhead (extra Replicas, Catalog copies, derived copies)", "repl_overhead")
    add("Live data on all nodes", "live_total")
    add("Backup: Originals", "backup_orig")
    add("Backup: Catalog and snapshots", "backup_db")
    add("Versioning overhead in backup history", "versioning")
    add("Backup overhead (total)", "backup_total")
    add("Total data stored (live and backup)", "stored")
    add("Repair reserve needed per node (rebuild headroom, F-08)", "absorb")
    rows.append(["Repair reserve needed as a share of a node volume (compare A-142: 5%)",
                 triple(lambda v: "%.1f%%" % (v * 100), [s["reserve_needed_frac"] for s in sts])])
    add("Usable capacity to provision (nodes and repositories, F-09)", "usable")
    add("Raw capacity to provision (usable times disk redundancy)", "raw")
    add("Largest node, raw (Hub)", "hub_raw")
    rows.append(["Originals per raw byte", triple(lambda v: "%.2f" % v, [s["efficiency"] for s in sts])])
    L += table(["%s: %s photos, %s videos, %d nodes" % (scn["name"], fmt_num(scn["photos"]), fmt_num(scn["videos"]), scn["nodes"]),
                "Low / Base / High"], rows)
    return L


def transfer_block(scn):
    sts = [storage(scn, PARAMS[c]) for c in CASES]
    rows = []
    for label, mbps in WIRED_LINKS:
        vals = [transfer(sts[i]["orig"] + sts[i]["db"], mbps * PARAMS[c]["eta_net"]) for i, c in enumerate(CASES)]
        rows.append([label, triple(fmt_time, vals)])
    for label, key in (("Typical Wi-Fi", "wifi_mbps"), ("Typical WAN uplink", "wan_up_mbps"), ("Typical WAN downlink", "wan_down_mbps")):
        vals = [transfer(sts[i]["orig"] + sts[i]["db"], PARAMS[c][key]) for i, c in enumerate(CASES)]
        rows.append([label, triple(fmt_time, vals)])
    return table(["%s: Originals plus Catalog, one copy" % scn["name"], "Low / Base / High"], rows)


def ops_block(scn, tier):
    ops = [operations(scn, PARAMS[c], tier) for c in CASES]
    rows = []

    def add(label, key, fn=fmt_time):
        rows.append([label, triple(fn, [o[key] for o in ops])])

    add("Initial replication (F-12)", "init_repl")
    add("Initial backup (F-13)", "init_backup")
    rows.append(["Bytes to rebuild after loss of one node", triple(fmt_bytes, [o["rebuild_bytes"] for o in ops])])
    add("Time_At_Risk of Critical assets after node failure (F-14)", "tar_crit")
    rows.append(["Time_At_Risk of Standard and Important assets after node failure", triple(fmt_time, [o["tar_std_imp"] for o in ops])])
    add("Important assets below target until (F-14)", "below_target_imp")
    add("Rebuild to full target (F-14)", "rebuild_all")
    add("Scrub pass of one node, no foreground load (F-15)", "scrub_idle")
    add("Scrub pass of one node, foreground load active (F-15)", "scrub_busy")
    rows.append(["Scrub utilisation of the cap at the tier cadences (F-16)",
                 triple(lambda v: "%.0f%%" % (v * 100), [o["scrub_util"] for o in ops])])
    add("Full restore, local repository (F-17)", "restore_local")
    add("Full restore, cloud repository over WAN downlink (F-17)", "restore_cloud")
    add("Restore of Critical assets and Catalog (F-18)", "restore_crit")
    add("Restore of Critical and Important assets and Catalog (F-18)", "restore_crit_imp")
    add("Database size", "st", lambda s: fmt_bytes(s["db"]))
    add("AI processing, initial pass (F-19)", "ai_time")
    rows.append(["Images in the initial AI pass", triple(fmt_num, [int(o["ai_images"]) for o in ops])])
    add("Burst import: time to the second Replica (F-20)", "burst_lag")
    return table(["%s on %s" % (scn["name"], tier["id"]), "Low / Base / High"], rows)


def section_results():
    L = []
    L.append("### 7.1 Storage (Requirement 17.2)")
    L.append("")
    for s in SCENARIOS:
        L += storage_block(s)
        L.append("")
    L.append("### 7.2 Transfer times (Requirement 17.3)")
    L.append("")
    for s in SCENARIOS:
        L += transfer_block(s)
        L.append("")
    L.append("### 7.3 Operations on the reference tier (Requirement 17.4)")
    L.append("")
    rows = []
    for s in SCENARIOS:
        t, ok = reference_tier(s)
        rows.append([s["name"], t["id"], "Yes" if ok else "No: no tier meets C1 to C3 in the high case"])
    L += table(["Scenario", "Reference tier (F-23)", "Meets C1 to C3 in the high case"], rows)
    L.append("")
    for s in SCENARIOS:
        t, _ = reference_tier(s)
        L += ops_block(s, t)
        L.append("")
    L.append("### 7.4 Base-case times by hardware tier")
    L.append("")
    for label, key in (("Full restore from a local repository", "restore_local"),
                       ("Time_At_Risk of Critical assets after node failure", "tar_crit"),
                       ("Scrub pass of one node, no foreground load", "scrub_idle"),
                       ("AI processing, initial pass", "ai_time")):
        rows = []
        for t in TIERS:
            rows.append([t["id"]] + [fmt_time(operations(s, PARAMS["base"], t)[key]) for s in SCENARIOS])
        L += table([label] + [s["name"] for s in SCENARIOS], rows)
        L.append("")
    L.append("### 7.5 Hardware tiers and the Library_Scenarios they support (Requirement 17.5)")
    L.append("")
    L.append("Each cell is the result for the base case, then the high case. `Yes` means C1 to C3 hold. Otherwise the failed criteria are listed. `AI` marks that the advisory criterion C4 also holds.")
    L.append("")
    rows = []
    for t in TIERS:
        cells = [t["id"]]
        for s in SCENARIOS:
            parts = []
            for c in ("base", "high"):
                fails, adv = check_support(s, PARAMS[c], t)
                parts.append(("Yes" if not fails else "No (%s)" % ",".join(fails)) + (", AI" if adv and not fails else ""))
            cells.append(" / ".join(parts))
        rows.append(cells)
    L += table(["Tier"] + [s["name"] for s in SCENARIOS], rows)
    L.append("")
    L.append("### 7.6 Comparison with RPO and RTO (Requirement 17.10)")
    L.append("")
    L.append("Base and high case on the reference tier. RPO and RTO are the tier values A-115 and A-116.")
    L.append("")
    rows = []
    for s in SCENARIOS:
        t, _ = reference_tier(s)
        for c in ("base", "high"):
            p = PARAMS[c]
            o = operations(s, p, t)
            rows.append([
                s["name"], c,
                "%s vs %s h: %s" % (fmt_time(o["burst_lag"]), p["rpo_crit_h"], "met" if o["burst_lag"] <= p["rpo_crit_h"] * HOUR else "exceeded"),
                "%s vs %s h: %s" % (fmt_time(o["restore_crit"]), p["rto_crit_h"], "met" if o["restore_crit"] <= p["rto_crit_h"] * HOUR else "exceeded"),
                "%s vs %s h: %s" % (fmt_time(o["restore_crit_imp"]), p["rto_imp_h"], "met" if o["restore_crit_imp"] <= p["rto_imp_h"] * HOUR else "exceeded"),
                "%s vs %s h: %s" % (fmt_time(o["restore_local"]), p["rto_std_h"], "met" if o["restore_local"] <= p["rto_std_h"] * HOUR else "exceeded"),
                "%s vs %s h: %s" % (fmt_time(o["restore_cloud"]), p["rto_std_h"], "met" if o["restore_cloud"] <= p["rto_std_h"] * HOUR else "exceeded"),
                "%s vs %s h: %s" % (fmt_time(o["tar_crit"]), p["rpo_crit_h"], "exceeds RPO" if o["tar_crit"] > p["rpo_crit_h"] * HOUR else "within RPO"),
            ])
    L += table(["Scenario", "Case", "Burst lag vs Critical RPO", "Critical restore vs Critical RTO",
                "Critical and Important restore vs Important RTO", "Full restore vs Standard RTO",
                "Full restore from cloud vs Standard RTO",
                "Critical Time_At_Risk vs Critical RPO"], rows)
    L.append("")
    L.append("### 7.7 Catalog authority failover write gap (A-F01, A-F03, A-F04, A-CM23)")
    L.append("")
    o = [operations(SCENARIOS[0], PARAMS[c], TIERS[0]) for c in CASES]
    rows = [["Automatic or semi-automatic: L + E (F-21)", triple(fmt_time, [x["failover_auto"] for x in o])],
            ["Manual: operator response time (F-21)", triple(fmt_time, [x["failover_manual"] for x in o])]]
    L += table(["Promotion path", "Low / Base / High"], rows)
    return L


def section_assumptions():
    rows = [[a, s, c] for a, s, c in ASSUMPTIONS]
    return table(["Identifier", "Statement", "Confidence"], rows)


SECTIONS = {"inputs": section_inputs, "results": section_results, "assumptions": section_assumptions}


def render(name):
    return "\n".join(SECTIONS[name]()) + "\n"


MARK = re.compile(r"(<!-- BEGIN GENERATED: (\w+) -->\n)(.*?)(<!-- END GENERATED: \2 -->)", re.S)


def update_doc(path, check):
    with open(path, encoding="utf-8", newline="") as f:
        text = f.read()
    nl = "\r\n" if "\r\n" in text else "\n"
    src = text.replace("\r\n", "\n")

    def sub(m):
        return m.group(1) + "\n" + render(m.group(2)) + "\n" + m.group(4)

    new = MARK.sub(sub, src)
    if check:
        return new == src
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new.replace("\n", nl))
    return True


def main(argv):
    if "--update-doc" in argv or "--check-doc" in argv:
        check = "--check-doc" in argv
        path = argv[argv.index("--check-doc" if check else "--update-doc") + 1]
        ok = update_doc(path, check)
        print("document matches the model" if (check and ok) else "document differs from the model" if check else "document updated")
        return 0 if ok else 1
    names = list(SECTIONS)
    if "--section" in argv:
        names = [argv[argv.index("--section") + 1]]
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    for name in names:
        sys.stdout.write(render(name))
        sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
