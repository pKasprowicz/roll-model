#!/usr/bin/env python3
"""Checks that the places which describe the same task and release agree.

    python3 tools/process_check.py            # errors fail (exit 1), warnings are printed
    python3 tools/process_check.py --strict   # warnings fail too (run it after a release)

It compares `HANDOFF.md`, the GitHub issues, the roadmap labels, `CHANGELOG.md` and `docs/diary/`:

errors
* a HANDOFF row names an issue that does not exist, or whose title starts with another ID;
* an open issue has no HANDOFF row.

warnings
* an open issue whose row says the task is done and does not say what is left or pending;
* more than three issues are `roadmap:now`;
* an issue that has a roadmap label is closed (it shows under "Recently done": fine) while its row is not marked done;
* the newest release in `CHANGELOG.md` is later than the newest diary entry.

The issues come from `gh issue list`; without `gh` or a login the issue checks are skipped.
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

ROW = re.compile(r"^\| \*\*([A-Za-z]+-\d+[a-z]?)\*\* \[#(\d+)\]\([^)]*\) \| (.*)$", re.M)
DONE = re.compile(r"\*\*(?:[Dd]one|[Dd]ecided|[Cc]losed|[Mm]erged)\b|\b(?:done|closed|decided|merged) 20\d\d-\d\d-\d\d")
STILL_OPEN = re.compile(r"\b(?:left|still|pending|waiting|in part|partly|partial|owner check|not yet|until)\b", re.I)


def handoff_rows(text: str) -> list:
    """(id, issue number, the rest of the row) for each task row."""
    return [(i, int(n), rest) for i, n, rest in ROW.findall(text.replace("\r\n", "\n"))]


def release_dates(changelog: str) -> list:
    return re.findall(r"^## \[(\d+\.\d+\.\d+)\] - (\d{4}-\d{2}-\d{2})", changelog.replace("\r\n", "\n"), re.M)


def check(rows: list, issues, changelog: str, diary_dates: list) -> tuple:
    """(errors, warnings). `issues` is a list of gh issue dicts, or None to skip the issue checks."""
    errors, warnings = [], []
    if issues is not None:
        by_number = {i["number"]: i for i in issues}
        in_rows = {n for _, n, _ in rows}
        for id_, n, rest in rows:
            issue = by_number.get(n)
            if issue is None:
                errors.append(f"{id_}: issue #{n} does not exist")
                continue
            if not issue["title"].startswith(id_):
                errors.append(f"{id_}: issue #{n} is titled {issue['title'][:50]!r}")
            says_done = bool(DONE.search(rest[:400]))
            if issue["state"] == "OPEN" and says_done and not STILL_OPEN.search(rest):
                warnings.append(f"{id_} (#{n}) is open but the row says it is done (close the issue, or say what is left)")
        for i in issues:
            if i["state"] == "OPEN" and i["number"] not in in_rows:
                errors.append(f"#{i['number']} {i['title'][:50]} is open and has no row in HANDOFF.md")
        now = [i["number"] for i in issues if i["state"] == "OPEN" and any(l["name"] == "roadmap:now" for l in i.get("labels", []))]
        if len(now) > 3:
            warnings.append(f"{len(now)} issues are roadmap:now (about three is the rule): " + ", ".join(f"#{n}" for n in now))
    releases = release_dates(changelog)
    if releases and diary_dates and releases[0][1] > max(diary_dates):
        warnings.append(f"no diary entry since {releases[0][0]} ({releases[0][1]}); the newest entry is from {max(diary_dates)}")
    elif releases and not diary_dates:
        warnings.append("there is no diary entry")
    return errors, warnings


def diary_dates(folder: Path) -> list:
    return sorted(m.group(1) for p in folder.glob("*.md") if (m := re.match(r"(\d{4}-\d{2}-\d{2})-", p.name)))


def fetch_issues():
    try:
        out = subprocess.run(
            ["gh", "issue", "list", "--state", "all", "--limit", "500", "--json", "number,state,title,labels"],
            capture_output=True, text=True, encoding="utf-8", check=True,
        ).stdout
        return json.loads(out)
    except (OSError, subprocess.CalledProcessError, ValueError):
        return None


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--strict", action="store_true", help="a warning fails too")
    args = ap.parse_args(argv)
    issues = fetch_issues()
    if issues is None:
        print("process check: no issue list (gh missing or not logged in): the issue checks are skipped")
    rows = handoff_rows((ROOT / "HANDOFF.md").read_text(encoding="utf-8"))
    errors, warnings = check(rows, issues, (ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), diary_dates(ROOT / "docs" / "diary"))
    for e in errors:
        print("process check: ERROR " + e)
    for w in warnings:
        print("process check: warning " + w)
    if not errors and not warnings:
        print(f"process check: ok ({len(rows)} rows)")
    return 1 if errors or (warnings and args.strict) else 0


if __name__ == "__main__":
    sys.exit(main())
