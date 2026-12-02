"""Documentation integrity check used by CI and locally.

Checks, using only the Python standard library:
  1. every relative Markdown link under docs/ resolves to an existing file;
  2. every Markdown file under docs/ has the five header fields;
  3. docs/03-governance/invariants.yaml has 34 entries with unique INV-nnn identifiers
     (a plain-text scan, so no YAML package is needed).
Exit code 0 when all pass, 1 otherwise. Prints each failure.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DOCS = os.path.join(ROOT, "docs")
HEADER_FIELDS = ["Title", "Status", "Version", "Last updated", "Linked requirements"]
failures = []


def strip_code(text):
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    return re.sub(r"`[^`\n]*`", "", text)


def md_files():
    for dirpath, _, names in os.walk(DOCS):
        for n in names:
            if n.endswith(".md"):
                yield os.path.join(dirpath, n)


def check_links_and_headers():
    count = 0
    for path in md_files():
        with open(path, encoding="utf-8-sig") as f:
            text = f.read()
        rel = os.path.relpath(path, ROOT)
        if "ADR-TEMPLATE" not in rel:
            for field in HEADER_FIELDS:
                if not re.search(r"\|\s*" + re.escape(field) + r"\s*\|", text):
                    failures.append(f"{rel}: header field missing: {field}")
        for target, _anchor in re.findall(r"\]\(([^)#\s]+)(#[^)]*)?\)", strip_code(text)):
            if re.match(r"^(https?:|mailto:)", target):
                continue
            count += 1
            if not os.path.exists(os.path.normpath(os.path.join(os.path.dirname(path), target))):
                failures.append(f"{rel}: unresolved link: {target}")
    return count


def check_invariants():
    path = os.path.join(DOCS, "03-governance", "invariants.yaml")
    with open(path, encoding="utf-8-sig") as f:
        ids = re.findall(r"^\s*-?\s*id:\s*(INV-\d+)", f.read(), flags=re.M)
    if len(ids) != 34:
        failures.append(f"invariants.yaml: expected 34 entries, found {len(ids)}")
    if len(set(ids)) != len(ids):
        failures.append("invariants.yaml: duplicate INV identifiers")
    return len(ids)


if __name__ == "__main__":
    links = check_links_and_headers()
    inv = check_invariants()
    for line in failures:
        print("FAIL", line)
    print(f"checked {links} relative links and {inv} invariants; {len(failures)} failure(s)")
    sys.exit(1 if failures else 0)
