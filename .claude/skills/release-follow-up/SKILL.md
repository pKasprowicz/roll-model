---
name: release-follow-up
description: Bring everything in step after a Roll Model release is out - diary entry, roadmap labels, issues, STATUS.md, HANDOFF, owner checks. Use when asked to "follow up the release", "do the post-release steps", after "cut release" has finished, or when tools/process_check.py warns that a release has no diary entry.
---

# After a release

For a **release candidate** (`-rc.N`) run `python3 tools/release.py after --candidate` instead and do only what it lists: a candidate has no diary entry, no roadmap change and closes no issue.

Run these in order. Nothing here releases, tags or pushes: the owner says "Push" for that.

1. **The release is really out.** `gh run list --limit 6`: the Release (tag), Release (main), Pages and CI runs are `success`. If not, stop and say so.
2. **The list.** `python3 tools/release.py after` prints the steps this skill carries out; `python3 tools/process_check.py --strict` shows what is out of step now (errors: a HANDOFF row without an issue or the reverse; warnings: a row saying done on an open issue, more than three `roadmap:now`, no diary entry since the release).
3. **Diary.** Use the `diary-entry` skill (`python3 tools/diary.py facts` first). One entry per release, or one for several releases that had none. Say what is not tried on a device.
4. **Roadmap labels.** An issue whose feature shipped but still waits for an owner check stays open and is `roadmap:now`; a finished one is closed (a `Closes #N` reaches it only through `main`). Keep `roadmap:now` to about three. Only issues a user cares about get a label, never `RV-*`.
5. **Issues and HANDOFF.** For each issue the release finished: close it with a comment naming the version, and make its HANDOFF row say "done" and the date. For each that stays open: comment "released in X, waiting for check N". The issue owns open or closed, HANDOFF owns the description, so change both together.
6. **STATUS.md.** Read the first paragraph and "Known gaps" against the changelog; remove what the release made untrue.
7. **Owner checks.** Add a check to `tools/owner_checks/data.py` for what the release changed that only the owner can verify (a device, ears, another OS), update `WAITING`, run `python3 tools/build_owner_checks.py` and commit the page. The title-bar build name (A6) is checked on every release archive.
8. **Verify and commit.** `python3 -m unittest discover -s tools -p "test_*.py"`, `python3 tools/build_site.py --out <scratch>`, `python3 tools/process_check.py --strict`. One commit per step, `docs:` messages with the attribution line. Then ask whether to push.
