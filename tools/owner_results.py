#!/usr/bin/env python3
"""Reads a results file made by docs/owner-checks.html and says what it holds.

    python3 tools/owner_results.py docs/owner-results/2026-12-11/results.md [--comments]

Prints one line per check (result, steps, issues, attachments) and checks that every attachment the
file names is next to it. With --comments it also prints, per check, the text of a GitHub issue comment
(nothing is posted: the AI session or a person does that). Exit code 1 when the file is malformed or
an attachment is missing. Standard library only.
"""
import argparse
import json
import re
import sys
from pathlib import Path

BLOCK = re.compile(r"```json\n(.*?)\n```", re.S)
SCHEMA = "roll-model-owner-results/1"


def load(path: Path) -> dict:
    """The machine-readable block at the end of a results file."""
    blocks = BLOCK.findall(path.read_text(encoding="utf-8"))
    if not blocks:
        raise ValueError("no ```json block: not a file made by owner-checks.html")
    data = json.loads(blocks[-1])
    if data.get("schema") != SCHEMA:
        raise ValueError(f"unknown schema {data.get('schema')!r}, expected {SCHEMA}")
    return data


def missing_attachments(data: dict, folder: Path) -> list:
    return [a for c in data["checks"] for a in c["attachments"] if not (folder / a).is_file()]


def summary_line(c: dict) -> str:
    t = c["tally"]
    return (f"{c['id']:<5} {c['result']:<13} {t['pass']} pass {t['fail']} fail {t['partial']} partial "
            f"{t['skipped']} skipped {t['open']} open   issues {', '.join(c['issues'])}   {len(c['attachments'])} attachments")


def comment(c: dict, session: dict) -> str:
    """The text of an issue comment for one check, in the repository's reporting format."""
    lines = [f"**Owner check {c['id']}: {c['result']}**", "",
             f"- Build: {session.get('develop_commit', '') or session.get('released', '')}",
             f"- Machine: {session.get('computer', '')}; output: {session.get('audio', '')}",
             f"- Steps: {c['tally']['pass']} pass, {c['tally']['fail']} fail, {c['tally']['partial']} partial, {c['tally']['skipped']} skipped"]
    if c["saw"]:
        lines.append(f"- What I saw: {c['saw']}")
    for s in c["steps"]:
        if s["status"] in ("fail", "partial") or s["note"]:
            lines.append(f"- {s['id']} ({s['status'] or 'note'}): {s['note']}")
    if c["attachments"]:
        lines.append("- Attached: " + ", ".join(c["attachments"]))
    return "\n".join(lines)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("results", type=Path)
    ap.add_argument("--comments", action="store_true")
    args = ap.parse_args()
    try:
        data = load(args.results)
    except (ValueError, json.JSONDecodeError) as e:
        print(f"{args.results}: {e}", file=sys.stderr)
        return 1
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    print(f"{args.results} · {data['session'].get('date', '?')} · uid {data.get('uid', '-')} · {len(data['checks'])} checks")
    for c in data["checks"]:
        print(summary_line(c))
    gone = missing_attachments(data, args.results.parent)
    for a in gone:
        print(f"MISSING attachment: {a}", file=sys.stderr)
    if args.comments:
        for c in data["checks"]:
            print("\n---\n" + comment(c, data["session"]))
    return 1 if gone else 0


if __name__ == "__main__":
    sys.exit(main())
