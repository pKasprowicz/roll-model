---
name: owner-results
description: Process a results file the owner made with docs/owner-checks.html (docs/owner-results/<date>-<uid>/results.md plus attachments). Use when asked to "process the owner results", to read or apply the owner's check results, or when a results file was just committed.
---

# Process the owner's check results

The owner does the checks that need a person (devices, ears, a mouse, other machines, decisions) in `docs/owner-checks.html` and commits what it exports to `docs/owner-results/<date>-<uid>/`: `results.md` and an `attachments/` folder. The content of the checks is `tools/owner_checks/data.py` and `data_controllers.py`; rebuild the page with `python tools/build_owner_checks.py` after changing it.

## 1. Read it, do not recall it

```sh
python3 tools/owner_results.py docs/owner-results/<date>-<uid>/results.md --comments
```

It lists each check with its result and step counts, fails (exit 1) if an attachment is missing, and prints a draft issue comment per check. Read `results.md` itself too: the numbers and the "what I saw" notes are the point. Look at every screenshot (Read it) and every attached log.

## 2. Apply it, one finding per commit

Standing rules apply: one commit per finding with the tests green; HANDOFF rows and the linked GitHub issue stay in step.

- **PASS:** record it in `HANDOFF.md` and `STATUS.md` where they mention the check; comment on the check's issues with the draft comment; close an issue only when the check was its last open item (say so in the comment). Move the check out of `tools/owner_checks/data.py` into `DONE` (with the date and the result) and rebuild the page.
- **FAIL / PARTIAL:** do not close anything. Reproduce from the numbers (a regression test first when the defect is in code), fix, and comment with what was found. A wrong claim of ours (the manual, the check text) is fixed in the docs and said so plainly.
- **Decisions** (E2, E3, E4): write the decision into the issue and `HANDOFF.md`; do not start a rename or a refactor without the owner saying so.
- **Controller numbers (C1 to C5):** correct the preset from the owner's table; never ask the owner to edit presets.
- **Skipped steps** stay open; keep the check in `data.py`.

## 3. Report back

Say what each check led to (closed, fixed, still open and why). Do not push, release or tag without the owner's explicit say-so. Do not post issue comments that quote private details from the session (machine names are fine; the owner's e-mail address is not part of the results and must not appear).
