# The documents in `docs/`

| Document | What it is | Current? |
|---|---|---|
| `developer/`, `manual/` | The templates of the developer guide and the user manual (built by `tools/build_devguide.py` and `tools/build_manual.py`); `manual/rudiments.json` is generated from the rudiment catalogue. | yes |
| `rudiments.md` | The catalogue of the 40 PAS rudiments as read off the chart, and its source. | yes |
| `hardware-test-plan.md` | The earlier step-by-step plan, with a results sheet, for the tasks that need the owner's drum module, controller and sound card. Superseded by `owner-checks.html` for the sessions still open; kept for the background and the sheet. | partly |
| `owner-checks.html` | A wizard for every check only the owner can do (devices, ears, a mouse, other machines, decisions): set-up, steps, forms for numbers and screenshots, and a button that makes one results file to commit under `owner-results/`. Built by `tools/build_owner_checks.py` from `tools/owner_checks/`. Open it from the disk. | yes |
| `owner-results/` | What those checks produced, one folder per session; read with `tools/owner_results.py` and the `owner-results` skill. | yes |
| `code-review-2026-11-01.md` | The review of 0.10.1 and its 47 findings (RV-*); the issues #60 to #106 track them. | yes, until they are done |
| `history/` | Frozen copies of notes that were once the status of the project, and the full text of the `HANDOFF.md` task rows that were shortened on 2026-12-15 (`handoff-rows-2026-12-15.md`). | no, kept for the decisions in them |
| `audio-engine-plan.md`, `audio-latency-study.md` | The plan of the audio engine (released as 0.8.0) and a study of what is left of its delay. | the decisions are, the plan is done |
| `input-formats-analysis.md`, `input-formats-decision-brief.md` | Background and decisions on score formats (only MIDI was added; everything else goes through MusicXML). | decided |
| `generic-midi-controller-concept.md` | The concept of the generic MIDI controller presets (built). | built |
| `name-ideas.md` | Names considered before "Roll Model". | no |
| `resume.md` | A prompt for resuming an AI session of 2026-10-30. | no |
