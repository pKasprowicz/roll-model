#!/usr/bin/env python3
"""Builds docs/owner-checks.html, the wizard for the checks only the owner can do.

    python3 tools/build_owner_checks.py [--out FILE] [--check]

The content is in tools/owner_checks/data.py and data_controllers.py, the page in
tools/owner_checks/app.html. The result is one file with the data inside: open it from the disk, no
server. --check validates the content and exits (used by the tests). Standard library only.
"""
import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "owner_checks"))
import data  # noqa: E402

ROOT = HERE.parent
DEFAULT_OUT = ROOT / "docs" / "owner-checks.html"
FIELD_TYPES = {"number", "long", "text", "choice", "attach", "table"}
COL_KINDS = {"ok", "number", "text"}
PLACEHOLDER = "/*__DATA__*/null"


def payload() -> dict:
    return {
        "schema": "roll-model-owner-results/1",
        "updated": data.UPDATED,
        "session_fields": data.SESSION_FIELDS,
        "preparation": data.PREPARATION,
        "checks": data.CHECKS,
        "done": data.DONE,
        "waiting": data.WAITING,
    }


def validate(p: dict) -> list:
    """Returns the problems in the content: duplicate ids, unknown field types, empty choices."""
    problems = []
    ids = [c["id"] for c in p["checks"]]
    for dup in {i for i in ids if ids.count(i) > 1}:
        problems.append(f"check id {dup} is used twice")
    for c in p["checks"]:
        seen = set()
        for pg in c["pages"]:
            for s in pg["steps"]:
                if s["id"] in seen:
                    problems.append(f"{c['id']}: step id {s['id']} is used twice")
                seen.add(s["id"])
                if not s["text"].strip():
                    problems.append(f"{c['id']}.{s['id']}: empty text")
                fseen = set()
                for f in s["fields"]:
                    where = f"{c['id']}.{s['id']}.{f['id']}"
                    if f["id"] in fseen:
                        problems.append(f"{where}: field id used twice")
                    fseen.add(f["id"])
                    if f["type"] not in FIELD_TYPES:
                        problems.append(f"{where}: unknown field type {f['type']}")
                    if f["type"] == "choice" and len(f["options"]) < 2:
                        problems.append(f"{where}: a choice needs two options")
                    if f["type"] == "table":
                        if not f["rows"] or not f["cols"]:
                            problems.append(f"{where}: empty table")
                        for k in f["cols"]:
                            if k["kind"] not in COL_KINDS:
                                problems.append(f"{where}: column kind {k['kind']}")
                        rids = [r["id"] for r in f["rows"]]
                        if len(set(rids)) != len(rids):
                            problems.append(f"{where}: row ids used twice")
    sf = [f["id"] for f in p["session_fields"]]
    if len(set(sf)) != len(sf):
        problems.append("session field ids used twice")
    return problems


def build(out: Path) -> None:
    p = payload()
    problems = validate(p)
    if problems:
        raise SystemExit("owner checks: " + "; ".join(problems))
    shell = (HERE / "owner_checks" / "app.html").read_text(encoding="utf-8")
    if PLACEHOLDER not in shell:
        raise SystemExit("owner checks: app.html has no data placeholder")
    # "</" inside the JSON would end the script element early.
    blob = json.dumps(p, ensure_ascii=False).replace("</", "<\\/")
    out.write_text(shell.replace(PLACEHOLDER, blob), encoding="utf-8")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    ap.add_argument("--check", action="store_true", help="validate the content and exit")
    args = ap.parse_args()
    if args.check:
        problems = validate(payload())
        print("\n".join(problems) or "ok")
        sys.exit(1 if problems else 0)
    build(args.out)
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
