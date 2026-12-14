# Owner results

What the owner's checks produced. Each session is a folder `YYYY-MM-DD-<uid>/` (the page adds a short random id, so two sessions of one day do not collide; older folders are just `YYYY-MM-DD/`) holding `results.md` (made by
`docs/owner-checks.html`, with a machine-readable block at the end) and `attachments/` (screenshots,
logs, reports). Read one with `python tools/owner_results.py <folder>/results.md --comments`; the
project skill `owner-results` says what to do with it.
