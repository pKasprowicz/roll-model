#!/usr/bin/env python3
"""Checks that a release is consistent, bumps the version, and prints what to do after it.

    python3 tools/release.py check                  # the repository is consistent at any time
    python3 tools/release.py check --release        # ... and ready to be tagged (run before `git tag`)
    python3 tools/release.py check --tag v0.10.7    # ... and the tag names the version (release.yml)
    python3 tools/release.py bump 0.11.0-rc.1       # the version in all five places
    python3 tools/release.py after                  # what to do once a release is out
    python3 tools/release.py after --candidate      # ... once a release candidate is out

Two kinds of tag are releases: `vX.Y.Z` (final) and `vX.Y.Z-rc.N` (a release candidate: a build of a
commit of `develop` for the owner and testers to try before the final one; GitHub shows it as a
pre-release, never as the latest release). The final release must be the candidate's code and nothing
else: `check --release` compares it with the newest candidate of its version.

What `check` looks at:

* the version is the same in `Cargo.toml`, `core/Cargo.toml`, both packages of `Cargo.lock` and the
  placeholder of `.github/ISSUE_TEMPLATE/bug_report.yml`, and is `X.Y.Z` or `X.Y.Z-rc.N`;
* `CHANGELOG.md` has a `## [Unreleased]` section; for a final version also a dated section for it that
  is the newest released one (a version is never bumped without its section);
* with `--release` or `--tag`, for a final version: `[Unreleased]` is empty, the version's section
  starts with the paragraph that becomes the text of the GitHub release page
  (`tools/release_notes.py`), and nothing under `src/`, `core/src/`, `core/tests/`, `build.rs`,
  `presets/` or `examples/` and no line of the Cargo files but the version lines differs from the newest
  candidate of that version (when there is one and git can say);
* for a candidate there is no changelog section: what it contains is `[Unreleased]`.

It changes nothing except for `bump`. Exit status 1 and one line per problem when it finds any.
"""
import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

VERSION = re.compile(r"^\d+\.\d+\.\d+(-rc\.\d+)?$")

# What a final release must not change after its candidate: the program and what it ships with.
CODE_PATHS = ("src/", "core/src/", "core/tests/", "tests/", "build.rs", "presets/", "examples/")
CARGO_FILES = ["Cargo.toml", "core/Cargo.toml", "Cargo.lock"]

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

AFTER_CANDIDATE = """After the release candidate is out (the Release workflow finished with success):

  1. Open the candidate from the GitHub pre-release page and read the title bar: it shows the plain
     candidate version, for example `0.11.0-rc.1` (owner check A6).
  2. Point the owner checks at it: the checks that wait for the release (tools/owner_checks/data.py)
     say "the candidate" and name its version; run tools/build_owner_checks.py and commit the page.
  3. Nothing else is announced: no diary entry, no roadmap change, no issue is closed by a candidate.
  4. A problem found in it is fixed on develop and the next candidate is `bump`ed and tagged
     (`-rc.2`); when a candidate is accepted, the final release changes only the version and the
     changelog (`check --release` says if it does more).
"""


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8").replace("\r\n", "\n")


def is_candidate(version: str) -> bool:
    return "-" in version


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
    if not VERSION.match(version):
        found.append(f"the version {version} is not X.Y.Z or X.Y.Z-rc.N")
        return found
    if tag is not None and tag != f"v{version}":
        found.append(f"the tag {tag} does not name the version {version}")
    sections = changelog_sections(changelog)
    unreleased = next((s for s in sections if s[0] == "Unreleased"), None)
    if unreleased is None:
        found.append("CHANGELOG.md has no `## [Unreleased]` section")
    if is_candidate(version):
        return found
    released = [s for s in sections if s[0] != "Unreleased"]
    if not released or released[0][0] != version:
        found.append(
            f"the newest released section of CHANGELOG.md is {released[0][0] if released else 'missing'}, "
            f"not {version} (bumping the version needs its section)"
        )
    elif released[0][1] is None:
        found.append(f"the section [{version}] has no date (`## [{version}] - YYYY-MM-DD`)")
    if release or tag is not None:
        if unreleased and "".join(unreleased[2]).strip():
            found.append("`[Unreleased]` is not empty: its entries belong under the release")
        if released and released[0][0] == version:
            first = next((l for l in released[0][2] if l.strip()), "")
            if not first or first.startswith("#"):
                found.append(f"the section [{version}] has no paragraph before its first ### (the release page text)")
    return found


def changed_since_candidate(changed_files: list, cargo_diff: str) -> list:
    """What differs from the candidate and may not: the code paths, and any line of the Cargo files that is
    not a version line. `cargo_diff` is a `git diff -U0` of the Cargo files."""
    found = [f"{p} differs from the candidate" for p in changed_files if p.startswith(CODE_PATHS)]
    for line in cargo_diff.split("\n"):
        if line[:1] in ("+", "-") and not line.startswith(("+++", "---")) and not re.match(r'^[+-]version = "', line):
            found.append(f"a Cargo file differs from the candidate in more than the version: {line[:60]}")
            break
    return found


def git(*args: str):
    try:
        out = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout
    except (OSError, subprocess.CalledProcessError):
        return None
    return out


def newest_candidate(version: str):
    """The newest tag `v<version>-rc.N`, or None (also when git cannot say)."""
    tags = git("tag", "--list", f"v{version}-rc.*")
    if not tags:
        return None
    numbered = [(int(m.group(1)), t) for t in tags.split() if (m := re.search(r"-rc\.(\d+)$", t))]
    return max(numbered)[1] if numbered else None


def candidate_problems(version: str) -> list:
    rc = newest_candidate(version)
    if rc is None:
        return []
    files = git("diff", "--name-only", rc)  # the candidate against the working tree: uncommitted changes count
    cargo = git("diff", "-U0", rc, "--", *CARGO_FILES)
    if files is None or cargo is None:
        return []
    return [f"{p} (since {rc})" for p in changed_since_candidate(files.split(), cargo)]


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


def set_toml_version(text: str, version: str) -> str:
    return re.sub(r'^version = "[^"]+"', f'version = "{version}"', text, count=1, flags=re.M)


def set_lock_versions(text: str, version: str) -> str:
    return re.sub(r'(name = "roll-model(?:-core)?"\nversion = )"[^"]+"', rf'\1"{version}"', text)


def set_placeholder(text: str, version: str) -> str:
    return re.sub(r'(placeholder: )"[^"]+"', rf'\1"{version}"', text, count=1)


def bump(version: str) -> None:
    """Writes `version` into the five places, keeping each file's line endings."""
    for path, change in [
        ("Cargo.toml", set_toml_version),
        ("core/Cargo.toml", set_toml_version),
        ("Cargo.lock", set_lock_versions),
        (".github/ISSUE_TEMPLATE/bug_report.yml", set_placeholder),
    ]:
        raw = (ROOT / path).read_bytes().decode("utf-8")
        new = change(raw.replace("\r\n", "\n"), version)
        if "\r\n" in raw:
            new = new.replace("\n", "\r\n")
        (ROOT / path).write_bytes(new.encode("utf-8"))


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("check", help="check the repository")
    c.add_argument("--release", action="store_true", help="also require it to be ready to tag")
    c.add_argument("--tag", help="also require this tag to name the version (implies --release)")
    b = sub.add_parser("bump", help="write a version into the five places")
    b.add_argument("version", help="X.Y.Z or X.Y.Z-rc.N")
    a = sub.add_parser("after", help="print what to do after a release")
    a.add_argument("--candidate", action="store_true", help="after a release candidate")
    args = ap.parse_args(argv)
    if args.cmd == "after":
        print(AFTER_CANDIDATE if args.candidate else AFTER)
        return 0
    if args.cmd == "bump":
        if not VERSION.match(args.version):
            print(f"release bump: {args.version} is not X.Y.Z or X.Y.Z-rc.N")
            return 1
        bump(args.version)
        print(f"release bump: {args.version} in Cargo.toml, core/Cargo.toml, Cargo.lock and bug_report.yml")
        return 0
    versions, changelog = gather()
    found = problems(versions, changelog, args.release, args.tag)
    version = next(iter(versions.values()))
    if not found and (args.release or args.tag) and version and not is_candidate(version):
        found = candidate_problems(version)
    for line in found:
        print("release check: " + line)
    if not found:
        print(f"release check: ok ({version})")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
