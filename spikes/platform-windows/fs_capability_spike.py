"""Phase 01 platform capability spike (RK-T01): Windows filesystem and media access.

Scope: language-independent capabilities that Phase 01 relies on. It does NOT test the
Rust core or the Flutter binding (ADR-001/ADR-002 are undecided for implementation).
Standard library plus optional Pillow. Runs entirely inside a temporary directory and
never touches user media. Prints one JSON document with a result per check.
"""
import hashlib
import json
import os
import shutil
import sqlite3
import stat
import subprocess
import sys
import tempfile
import threading
import time

RESULTS = []


def check(name, fn):
    try:
        ok, detail = fn()
    except Exception as exc:  # a failing probe is a finding, not a crash
        ok, detail = False, f"exception: {type(exc).__name__}: {exc}"
    RESULTS.append({"check": name, "result": "PASS" if ok else "FAIL", "detail": detail})


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main():
    root = tempfile.mkdtemp(prefix="p01spike_")
    try:
        src = os.path.join(root, "source")
        store = os.path.join(root, "store")
        os.makedirs(src)
        os.makedirs(store)

        # 1. Recursive discovery incl. unicode, spaces, long paths.
        def discovery():
            names = ["a b.jpg", "tên-ảnh-việt.jpg", "日本語.mp4", "UPPER.JPG", "upper.jpg" + ".x"]
            deep = os.path.join(src, *["d" * 40] * 6)
            os.makedirs("\\\\?\\" + deep)
            for n in names:
                with open(os.path.join(src, n), "wb") as f:
                    f.write(n.encode("utf-8"))
            with open("\\\\?\\" + os.path.join(deep, "deep.jpg"), "wb") as f:
                f.write(b"deep")
            found = [os.path.join(dp, fn) for dp, _, fns in os.walk("\\\\?\\" + src) for fn in fns]
            return len(found) == len(names) + 1, f"found {len(found)} of {len(names) + 1}; deepest path length {len(deep)}"
        check("recursive discovery incl. unicode and >260 char path", discovery)

        # 2. Case-insensitive filesystem: two names differing only by case collide.
        def case_collision():
            p1, p2 = os.path.join(src, "Case.jpg"), os.path.join(src, "case.jpg")
            with open(p1, "wb") as f:
                f.write(b"1")
            with open(p2, "wb") as f:
                f.write(b"2")
            files = [n for n in os.listdir(src) if n.lower() == "case.jpg"]
            return len(files) == 1, f"names differing only by case map to {len(files)} file (case-insensitive: identity must never rely on file name)"
        check("case-insensitive name collision observed", case_collision)

        # 3. Read-only open + hash is non-modifying (mtime and bytes unchanged).
        def read_only_hash():
            p = os.path.join(src, "a b.jpg")
            before = (os.stat(p).st_mtime_ns, sha256(p))
            time.sleep(0.01)
            after = (os.stat(p).st_mtime_ns, sha256(p))
            return before == after, "mtime_ns and sha256 identical across a read-only hash pass"
        check("read-only hash does not modify source", read_only_hash)

        # 4. Write-once store object: read-only attribute makes write-open fail.
        def readonly_attribute():
            p = os.path.join(store, "obj1")
            with open(p, "wb") as f:
                f.write(b"original")
            os.chmod(p, stat.S_IREAD)
            try:
                open(p, "r+b").close()
                return False, "write-open succeeded on a read-only object (attribute is not enforcement)"
            except PermissionError:
                return True, "write-open refused with PermissionError once the read-only attribute is set"
            finally:
                os.chmod(p, stat.S_IWRITE | stat.S_IREAD)
        check("write-open refused on read-only stored object", readonly_attribute)

        # 5. Read-only attribute is advisory for the owner: owner can clear it (limit of the mechanism).
        def owner_can_clear():
            p = os.path.join(store, "obj2")
            with open(p, "wb") as f:
                f.write(b"x")
            os.chmod(p, stat.S_IREAD)
            os.chmod(p, stat.S_IWRITE | stat.S_IREAD)
            with open(p, "r+b") as f:
                f.write(b"y")
            return True, "owner process can clear the attribute and rewrite: the attribute alone does not satisfy INV-001; the storage port must also refuse overwrite and verification must detect change"
        check("limit: attribute alone is not immutability", owner_can_clear)

        # 6. NTFS deny-write ACE via icacls (stronger local protection candidate).
        def acl_deny_write():
            p = os.path.join(store, "obj3")
            with open(p, "wb") as f:
                f.write(b"acl")
            user = os.environ.get("USERNAME", "")
            r = subprocess.run(["icacls", p, "/deny", f"{user}:(W,WD,AD,DC)"], capture_output=True, text=True)
            if r.returncode != 0:
                return False, f"icacls deny failed: {r.stderr.strip() or r.stdout.strip()}"
            try:
                open(p, "r+b").close()
                refused = False
            except PermissionError:
                refused = True
            subprocess.run(["icacls", p, "/remove:d", user], capture_output=True, text=True)
            return refused, "deny-write ACE refused write-open for the owner; ACE removable by owner (defence in depth, not a security boundary against the same user)"
        check("NTFS deny-write ACE refuses write-open", acl_deny_write)

        # 7. Atomic write-once publish: temp file + os.replace; exclusive create refuses overwrite.
        def exclusive_create():
            p = os.path.join(store, "addr_abc")
            with open(p, "xb") as f:
                f.write(b"first")
            try:
                with open(p, "xb") as f:
                    f.write(b"second")
                return False, "exclusive create allowed a second write"
            except FileExistsError:
                return open(p, "rb").read() == b"first", "exclusive create ('xb') refused overwrite of an existing content address"
        check("exclusive create refuses overwrite of an existing object", exclusive_create)

        # 8. SQLite WAL on NTFS and single-writer behaviour (ADR-006, INV single writer).
        def sqlite_wal():
            db = os.path.join(root, "catalog.db")
            c1 = sqlite3.connect(db, timeout=0.2, isolation_level=None)
            mode = c1.execute("PRAGMA journal_mode=WAL").fetchone()[0]
            c1.execute("CREATE TABLE t(x)")
            c1.execute("BEGIN IMMEDIATE")
            c2 = sqlite3.connect(db, timeout=0.2, isolation_level=None)
            try:
                c2.execute("BEGIN IMMEDIATE")
                second = "second writer acquired lock (unexpected)"
                ok = False
            except sqlite3.OperationalError as exc:
                second = f"second writer refused: {exc}"
                ok = True
            c1.execute("ROLLBACK")
            c1.close()
            c2.close()
            return mode.lower() == "wal" and ok, f"journal_mode={mode}; {second}"
        check("SQLite WAL enabled and a second concurrent writer is refused", sqlite_wal)

        # 9. Crash safety: kill a writer mid-transaction; no partial row after reopen.
        def sqlite_crash():
            db = os.path.join(root, "crash.db")
            code = (
                "import sqlite3,os,sys;c=sqlite3.connect(sys.argv[1],isolation_level=None);"
                "c.execute('PRAGMA journal_mode=WAL');c.execute('CREATE TABLE t(x)');"
                "c.execute('BEGIN');c.execute(\"INSERT INTO t VALUES('partial')\");os._exit(1)"
            )
            subprocess.run([sys.executable, "-c", code, db])
            c = sqlite3.connect(db)
            n = c.execute("SELECT COUNT(*) FROM t").fetchone()[0]
            c.close()
            return n == 0, f"rows visible after a hard kill inside an open transaction: {n}"
        check("uncommitted transaction vanishes after process kill", sqlite_crash)

        # 10. fsync + replace durability primitive available.
        def fsync_replace():
            tmp, dst = os.path.join(store, "t.tmp"), os.path.join(store, "t.final")
            with open(tmp, "wb") as f:
                f.write(b"data")
                f.flush()
                os.fsync(f.fileno())
            os.replace(tmp, dst)
            return os.path.exists(dst) and not os.path.exists(tmp), "fsync then os.replace publishes atomically on NTFS"
        check("fsync plus atomic replace", fsync_replace)

        # 11. Media metadata: EXIF via Pillow (optional) and ffprobe presence for video.
        def exif():
            try:
                from PIL import Image
            except ImportError:
                return False, "Pillow not installed"
            p = os.path.join(src, "exif.jpg")
            im = Image.new("RGB", (8, 8), "red")
            ex = Image.Exif()
            ex[0x0132] = "2024:05:06 07:08:09"
            im.save(p, exif=ex)
            got = Image.open(p).getexif().get(0x0132)
            return got == "2024:05:06 07:08:09", f"EXIF DateTime round-trip: {got}"
        check("image metadata (EXIF) readable with Pillow", exif)

        def ffprobe():
            path = shutil.which("ffprobe")
            return path is not None, f"ffprobe on PATH: {path}" if path else "ffprobe not on PATH: video metadata extraction needs a bundled parser decision"
        check("video metadata tool available (ffprobe)", ffprobe)

        # 12. Parser isolation primitive: child process with a hard timeout and killable.
        def child_timeout():
            code = "import time;time.sleep(30)"
            t0 = time.time()
            try:
                subprocess.run([sys.executable, "-c", code], timeout=0.5)
                return False, "child was not interrupted"
            except subprocess.TimeoutExpired:
                return time.time() - t0 < 5, "a hung parser child process is killed by the parent after the timeout"
        check("parser child process can be time-limited and killed", child_timeout)

        # 13. Job object memory limit available through ctypes (Windows process isolation).
        def job_object():
            import ctypes
            from ctypes import wintypes
            k = ctypes.windll.kernel32
            h = k.CreateJobObjectW(None, None)
            return bool(h), f"CreateJobObjectW handle: {bool(h)} (usable for memory/process-count limits and kill-on-close)"
        check("Windows Job Object creatable for parser sandbox limits", job_object)
    finally:
        shutil.rmtree("\\\\?\\" + root, ignore_errors=True)

    print(json.dumps({"platform": sys.platform, "python": sys.version.split()[0], "results": RESULTS}, indent=2, ensure_ascii=False))
    return 0 if all(r["result"] == "PASS" for r in RESULTS) else 1


if __name__ == "__main__":
    sys.exit(main())
