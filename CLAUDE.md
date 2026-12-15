# Roll Model

Rust (eframe/egui 0.29) desktop app: MusicXML drum score + Roland V31 MIDI capture + performance grading.

- Start with `STATUS.md` (what is true now: architecture, invariants, known gaps) and `HANDOFF.md` (the task list; every open task is also a GitHub issue).
- User docs: `README.md`.
- Build/test: `cargo build`, `cargo test` (Linux needs `libasound2-dev pkg-config`). Format with `cargo fmt` (`rustfmt.toml`) and keep `cargo clippy --all-targets -- -D warnings` clean: CI checks both.
- Versioning is SemVer (see `README.md`): release tags `vX.Y.Z`, user-visible changes go under `[Unreleased]` in `CHANGELOG.md`. Files use LF (`.gitattributes`); when a script edits a file, do not match on `\r\n`.

## Working rules (the owner's, kept here so any session has them)

- **Ask before anything that leaves the machine or cannot be undone:** push `develop`, tag, release, release candidate. "Push" or "cut release" from the owner is the go-ahead for that one action. Before a test that needs hardware, say which device or interface to connect and wait.
- **One commit per change, tests green** (`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `python -m unittest discover -s tools -p "test_*.py"`). Commit messages end with the `Co-Authored-By` line the session gives.
- **Issue, HANDOFF row and roadmap label say the same thing.** The issue owns open or closed (`Closes #N` closes it when the commit reaches `main`); `HANDOFF.md` owns the description. When a task changes, change both in the same step, and leave an issue open while an owner check (`tools/owner_checks/data.py`) is still waiting.
- **What only the owner can verify** (a device, ears, a mouse, another OS) is a check in `docs/owner-checks.html`, built from `tools/owner_checks/` (`python3 tools/build_owner_checks.py`, committed); the owner's results file goes to `docs/owner-results/<date>-<uid>/` and is read with the `owner-results` skill.
- Say what is not tried: "tested against a fake" is not "works". No secrets, no private details in issues or commits.

## Release

A **release candidate** (`vX.Y.Z-rc.N`) comes first when the release has something only the owner can try on a real build (a device, ears, the tag build itself): `python3 tools/release.py bump X.Y.Z-rc.1`, `cargo build` (updates `Cargo.lock`), `python3 tools/release.py check --tag vX.Y.Z-rc.1`, commit `release: X.Y.Z-rc.1` on `develop`, tag, push the tag (the workflow publishes a GitHub pre-release; `release.py after --candidate` lists what follows). The final release below is then only the version bump and the changelog: `release.py check --release` fails when anything else under `src/`, `core/` or the Cargo files differs from the newest candidate.

1. `[Unreleased]` in `CHANGELOG.md` becomes `## [X.Y.Z] - date` with a short paragraph under it (the text of the GitHub release page), then an empty `## [Unreleased]` above it.
2. Bump `Cargo.toml`, `core/Cargo.toml`, `Cargo.lock` (both packages) and the placeholder in `.github/ISSUE_TEMPLATE/bug_report.yml`; run `python3 tools/release.py check --release`, then fmt, clippy and the tests.
3. Commit `release: X.Y.Z`; merge `develop` into `main` with `--no-ff` ("Merge develop: release X.Y.Z"); tag `vX.Y.Z`; push `main`, the tag and `develop`. The tag builds the release (`release.yml` runs the same check); `main` rebuilds the site.
4. When the workflows are green, use the `release-follow-up` skill (or run `python3 tools/release.py after` and do what it lists: diary entry, roadmap labels, issues, `STATUS.md`, HANDOFF, owner checks). `python3 tools/process_check.py` (CI runs it) says when HANDOFF, the issues, the roadmap labels and the diary disagree.
- Score positions are quarter notes (`q`); convert to seconds only via `TempoMap`. The GUI/MIDI/audio-free part (it still does the file I/O of settings, progress, presets and score files) (`analysis`, `import`, `notation`, `practice_tempo`, `score`, `drums`, `xml`, `rudiments`, `trigger`, `controller`, `controller_layout`, `config`, `cues`, `clock`) is the crate `core/` (`roll-model-core`); it must not depend on the app crate or on eframe, midir or cpal.
