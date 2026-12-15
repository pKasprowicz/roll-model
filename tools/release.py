#!/usr/bin/env python3
"""Checks that a release is consistent, and prints what to do after it.

    python3 tools/release.py check                  # the repository is consistent at any time
    python3 tools/release.py check --release        # ... and ready to be tagged (run before `git tag`)
    python3 tools/release.py check --tag v0.10.7    # ... and the tag names the version (release.yml)
    python3 tools/release.py after                  # what to do once the release is out

What `check` looks at:

* the version is the same in `Cargo.toml`, `core/Cargo.toml`, both packages of `Cargo.lock` and the
  placeholder of `.github/ISSUE_TEMPLATE/bug_report.yml`;
* `CHANGELOG.md` has a `## [Unreleased]` section and a dated section for that version, and the
  newest released section is that version (a version is never bumped without its section);
* with `--release` or `--tag`: `[Unreleased]` is empty, and the version's section starts with the
  paragraph that becomes the text of the GitHub release page (`tools/release_notes.py`).

It reads files only and changes nothing. Exit status 1 and one line per problem when it finds any.
"""
import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

AFTER = """After the release is out (the Release, Pages and CI workflows finished with success):

  1. Diary: write an entry for the release (skill `diary-entry`; `python3 tools/diary.py facts`).
  2. Roadmap: move issues between the roadmap:now/next/later labels; an issue whose feature shipped
     but still waits for an owner check stays open and loses `roadmap:next`.
  3. Issues: close the ones the release finishes (a `Closes #N` reaches them only through `main`),
     and comment the version on those that stay open.
  4. STATUS.md: read "Known gaps" and the first paragraph; remove what the release made untrue.
  5. HANDOFF.md: every row of a finished task says so, and its issue is closed.
  6. Owner checks: add the checks the release needs to tools/owner_checks/data.py (WAITING), run
     tools/build_owner_checks.py, commit the page.
  7. Open the release build once and read the title bar: a tag build shows the plain version
     (owner check A6).
  8. `python3 tools/process_check.py --strict`: HANDOFF, the issues, the roadmap labels and the diary
     agree (CI runs it without --strict on every push).
"""


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8").replace("\r\n", "\n")


def toml_version(text: str):
    m = re.search(r'^version = "([^"]+)"', text, re.M)
    return m.group(1) if m else None


def lock_versions(text: str) -> dict:
    return {name: ver for name, ver in re.findall(r'name = "(roll-model(?:-core)?)"\nversion = "([^"]+)"', text)}


def placeholder_version(text: str):
    m = re.search(r'placeholder: "([^"]+)"', text)
    return m.group(1) if m else None


def changelog_sections(text: str) -> list:
    """(version, date or None, body lines) for each `## [..]` section, newest first."""
    lines = text.split("\n")
    heads = [i for i, l in enumerate(lines) if l.startswith("## [")]
    out = []
    for n, i in enumerate(heads):
        end = heads[n + 1] if n + 1 < len(heads) else len(lines)
        m = re.match(r"## \[([^\]]+)\](?: - (\d{4}-\d{2}-\d{2}))?\s*$", lines[i])
        if m:
            out.append((m.group(1), m.group(2), lines[i + 1:end]))
        else:
            out.append((lines[i], None, lines[i + 1:end]))
    return out


def problems(versions: dict, changelog: str, release: bool, tag=None) -> list:
    """Everything wrong, as sentences. `versions` maps a file to the version it names."""
    found = []
    distinct = set(v for v in versions.values())
    if len(distinct) != 1 or None in distinct:
        found.append("the version differs between files: " + ", ".join(f"{k} {v}" for k, v in versions.items()))
        return found
    version = distinct.pop()
    if tag is not None and tag != f"v{version}":
        found.append(f"the tag {tag} does not name the version {version}")
    sections = changelog_sections(changelog)
    names = [s[0] for s in sections]
    if "Unreleased" not in names:
        found.append("CHANGELOG.md has no `## [Unreleased]` section")
    released = [s for s in sections if s[0] != "Unreleased"]
    if not released or released[0][0] != version:
        found.append(
            f"the newest released section of CHANGELOG.md is {released[0][0] if released else 'missing'}, "
            f"not {version} (bumping the version needs its section)"
        )
    elif released[0][1] is None:
        found.append(f"the section [{version}] has no date (`## [{version}] - YYYY-MM-DD`)")
    if release or tag is not None:
        unreleased = next((s for s in sections if s[0] == "Unreleased"), None)
        if unreleased and "".join(unreleased[2]).strip():
            found.append("`[Unreleased]` is not empty: its entries belong under the release")
        if released and released[0][0] == version:
            first = next((l for l in released[0][2] if l.strip()), "")
            if not first or first.startswith("#"):
                found.append(f"the section [{version}] has no paragraph before its first ### (the release page text)")
    return found


def gather() -> tuple:
    lock = lock_versions(read("Cargo.lock"))
    versions = {
        "Cargo.toml": toml_version(read("Cargo.toml")),
        "core/Cargo.toml": toml_version(read("core/Cargo.toml")),
        "Cargo.lock roll-model": lock.get("roll-model"),
        "Cargo.lock roll-model-core": lock.get("roll-model-core"),
        "bug_report.yml": placeholder_version(read(".github/ISSUE_TEMPLATE/bug_report.yml")),
    }
    return versions, read("CHANGELOG.md")


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check", help="check the repository")
    c.add_argument("--release", action="store_true", help="also require it to be ready to tag")
    c.add_argument("--tag", help="also require this tag to name the version (implies --release)")
    sub.add_parser("after", help="print what to do after a release")
    args = ap.parse_args(argv)
    if args.cmd == "after":
        print(AFTER)
        return 0
    versions, changelog = gather()
    found = problems(versions, changelog, args.release, args.tag)
    for line in found:
        print("release check: " + line)
    if not found:
        print(f"release check: ok ({next(iter(versions.values()))})")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
