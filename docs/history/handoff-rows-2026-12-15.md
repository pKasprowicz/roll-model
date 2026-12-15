# HANDOFF rows as they were on 2026-12-15

> The full text of the task rows that `HANDOFF.md` now carries in short form (one row per heading, the heading is the task's ID). Frozen: the rows in `HANDOFF.md` are the live ones.

## FEAT-7

| **FEAT-7** [#110](https://github.com/pKasprowicz/roll-model/issues/110) | MIDI clock output during recording — **done 2026-11-07, on develop:** a take's click run carries the clock cues (`plan_clock`, shared with Listen), the MIDI output opens for the clock alone, a calibration sends none; tested with the fake output, and the owner observed the clock during a recording on a device. A run now also logs the MIDI output it opened and what the clock did (`roll-model.log`) | code, device |

## FEAT-8

| **FEAT-8** [#111](https://github.com/pKasprowicz/roll-model/issues/111) | A single rudiment played for N passes — refined 2026-11-02: N counts passes (not the pattern repeats), Listen and recording, one take per pass plus a summary, a count that replaces the loop switch, stop with a message; built together with FEAT-10; roadmap:next — **Listen part done 2026-11-04, verified by the owner 2026-12-11 (A1):** `config::Passes` (1 to 99 or unlimited, saved as `passes`), the player stops after N (`SoundSwitches::passes`), the `loop` checkbox is a `passes` box on both tabs, the controller value `passes`, a status line at the end. **Recording N passes built 2026-12-11, **released in 0.10.7:** one take per pass, back to back, each with its own count-in; a status line sums the passes up; Stop ends the run (`app::take::Run`, `start_take`/`begin_take`/`go_on_with_the_run`); owner check A5 pending | code |

## FEAT-10

| **FEAT-10** [#113](https://github.com/pKasprowicz/roll-model/issues/113) | Play the selected segment of a song for N passes — refined 2026-11-02: as FEAT-8, built together; roadmap:next — **Listen part done 2026-11-04, verified by the owner 2026-12-11 (A1):** `config::Passes` (1 to 99 or unlimited, saved as `passes`), the player stops after N (`SoundSwitches::passes`), the `loop` checkbox is a `passes` box on both tabs, the controller value `passes`, a status line at the end. **Recording N passes built 2026-12-11, **released in 0.10.7:** one take per pass, back to back, each with its own count-in; a status line sums the passes up; Stop ends the run (`app::take::Run`, `start_take`/`begin_take`/`go_on_with_the_run`); owner check A5 pending | code |

## AUD-8

| **AUD-8** [#45](https://github.com/pKasprowicz/roll-model/issues/45) | Hardware validation of the new engine: **load and soak done** (found and fixed a late first click per looped pass), **the owner tried unplugging, a change of the Windows default output and a looping Listen with a ramp (2026-10-30)**: unplugging and a missing named output behave as designed, no late sounds at a 300 % ramp, and the default change was *not* followed (the stream stayed on the old output), now fixed in `AudioOutput::ensure` (`must_reopen`); tried again on the fixed build: the sound follows the change; the Sound page's "System default (name)" label did not, now refreshed at each start (not re-tried by eye). **Done**; the issue closes when the branch reaches `main`. Results sheet in the plan | device |

## AUD-9

| **AUD-9** [#46](https://github.com/pKasprowicz/roll-model/issues/46) | Go/no-go on a low-latency `IAudioClient3` backend (`wasapi` crate): **evidence says no-go** on two machines (the Realtek, Bluetooth, USB audio, AMD HD Audio and Steam drivers all offer exactly one shared-mode period, 10 ms; see the plan), **decided no-go by the owner (2026-10-30); nothing to build, revisit only if a driver with a period range turns up (AUD-10 found none on the inbox driver)** | decision |

## AUD-10

| **AUD-10** [#47](https://github.com/pKasprowicz/roll-model/issues/47) | Try Microsoft's inbox *High Definition Audio Device* driver on an onboard codec (the first machine's Realtek) and run the shared-mode period query before and after: Microsoft documents 128-480 frames for it, and a vendor driver may be what hides the range. A minimum below 480 would reopen AUD-9 for onboard codecs. **Done 2026-10-30: negative** (480 frames on both the vendor and the inbox driver; AUD-9 stays closed). Reversible; see `docs/audio-latency-study.md` (also: the endpoint buffer is 22 ms and cannot be lowered by asking) | device, decision |

## AUD-11

| **AUD-11** [#48](https://github.com/pKasprowicz/roll-model/issues/48) | Delay the MIDI click by `display_delay` when audio and MIDI sound together: **built on `develop`** (`PlayOptions::midi_delay`, `ClickOptions::midi_delay`, `DeviceSink`; one setting, `sync_display`); **tried with the V31 on a second PC (2026-10-31)**: after Calibrate (audio click only), the MIDI-based and the PC-based clicks were heard at the same moment; by ear only, not measured | device |

## AUD-13

| **AUD-13** [#50](https://github.com/pKasprowicz/roll-model/issues/50) | Repeat `examples/audio_latency.rs` with the Realtek vendor driver and the USB interface (E3), and compare enhancements on/off: **done 2026-10-31**: the vendor and inbox drivers and the enhancements give the same 45.16 ms; the USB Audio Box gives about 150 ms in a loopback (hub or direct port), most of it on its input side (cross runs: 119 and 68 ms). No manual tip follows. Not run: the doubled sound starts of E2 (`tools/audio_baseline.ps1`), because nothing depends on it. Details in `docs/audio-latency-study.md` | device |

## PLAT-1

| **PLAT-1** [#115](https://github.com/pKasprowicz/roll-model/issues/115) | Keep the screen from locking — refined 2026-11-02: always while the program is open, on by default with a switch, Windows first; roadmap:next — **built 2026-11-04, on develop:** `src/wake.rs` (the `keepawake` crate on Windows, so the crate has no `unsafe` and forbids it), the `keep_awake` setting (on by default) and the switch under Settings → General → Screen; the system is asked once per change, with a fake backend in the tests. **Verified by the owner on Windows 2026-12-11 (A3); closed. Left: nothing on Windows; the former device check** (wait out the screen timeout with the program open, then with the switch off), and Linux and macOS (with AUD-14, #51) | code, device |

## IMP-5

| **IMP-5** [#56](https://github.com/pKasprowicz/roll-model/issues/56) | Quality of the export route: **partly done 2026-11-01**: 102 open MusicXML files from other programs and test suites (MuseScore, Finale, libmusicxml, Verovio and others) were run through the importer: 101 open (the other is not a score), none crashes; found and fixed measure repeats (the "simile" sign). **Still needed from the owner**: own drum exports from MuseScore 4, Guitar Pro 8, Sibelius and Dorico, opened and checked by eye, and the list of tested programs in the manual **The owner's MuseScore song as `.mid` and `.mxl` (2026-11-01)**: both open; the MIDI route reproduces all 990 notes at the MusicXML's positions on the auto grid, and all 991 with the 1/32 grid (one 32nd note is merged on the sixteenth grid); the MIDI file ends at its last note while the MusicXML keeps 12 trailing empty bars; a `.mscz` gives the export hint; the owner's `.mxl` renamed `.mxl.zip` opens too (the content decides). Not kept in the repository (a copyrighted song). **Open files from other programs, run through the importer (2026-11-01)**: drum files from MuseScore 0.7 to 4.3.2, Guitar Pro 8.0.2 and 8.1.3, Finale 2008, 27 and 28, SmartScore and BandBuddy all open with sensible lanes; 37 Dorico 5 and 17 Sibelius files (scorewriter-comparison, no percussion in them) open without error. **No Sibelius or Dorico drum export was found anywhere open**; a Sibelius-style export (one *Drum Set* instrument, no General MIDI numbers) is covered by a fixture that reads the lanes from the staff positions. Still wanted: a real drum export from Sibelius, Dorico and Guitar Pro 8. | code, device |

## RV-10

| **RV-10** [#69](https://github.com/pKasprowicz/roll-model/issues/69) | Practice state is swapped by hand (`Parked`) instead of modelled (S2, effort M) — **done 2026-11-02, in 0.10.4 (after 0.10.3):** `Practice` holds every field of a source and `activate` swaps the two whole, so no field can be left out; `score_practice()` names the Score tab's practice; `show_tab` changes a tab and puts its practice in place at once, so `sync_source` runs once a frame instead of twice. Decided against an array indexed by source: two named fields keep borrows of `practice` and `parked` disjoint | code |

## RV-12

| **RV-12** [#71](https://github.com/pKasprowicz/roll-model/issues/71) | Two command paths (keyboard vs controller) with different rules, and match guards with side effects (S2, effort M) — **done 2026-11-02, in 0.10.4:** the keys, and now the buttons of the screen (Record, Stop, Listen, click, notes, loop, metronome start), call `press` like the controller buttons; the lock of a recording is asked once (`allowed_now`, `locked_by_recording`) before the action is looked at; `press`, `turn` and `set` have no wildcard arm. A separate `perform(Intent)` was not added: `press` is that one function. `in_context` stays, named and documented at its three call sites in `run_command` | code |

## RV-13

| **RV-13** [#72](https://github.com/pKasprowicz/roll-model/issues/72) | `DrumApp` is still a god object; the split was by file, not by responsibility (S2, effort L) — **done 2026-11-02:** the state `DrumApp` held is in types with private fields and methods, each tested without it: `Practice` (RV-10), `Debounce` (RV-31), `Playback` (`playback_state.rs`), `MetroState` (`metro_state.rs`), `MidiState` (`midi_state.rs`) and `Take`/`Plan` (`take.rs`: recording a hit, grading on a hit or every 50 ms, ending, the figures and the played notes). `Controller` keeps its fields to its own folder. What is still a plain struct is small: `Calibration` and `ViewState` | code |

## RV-14

| **RV-14** [#73](https://github.com/pKasprowicz/roll-model/issues/73) | Domain logic and data live in the GUI crate (S2, effort M) — **in part 2026-11-02, in 0.10.4; more on develop:** `core/src/practice.rs` holds `register_tap`, `shifted_range`/`Direction`, `worst_measure`, `nudged_volume`, `Ramp` and `ClickLevel`; `core/src/cues.rs` holds `Sound`, `Cue`, `velocity_for`, `cues` and `metronome_cues`, and `core/src/clock.rs` the MIDI clock, with their tests (`Subdivision`, `Click` and the calibration median were moved earlier; `Take` and `Plan` have their own module in the app crate). Left: `plan_run` and `TakeSummary`, which hold `Instant`s and the app's state | code |

## RV-15

| **RV-15** [#74](https://github.com/pKasprowicz/roll-model/issues/74) | Core is not as pure as `CLAUDE.md` claims (S3, effort S to M) — **done 2026-11-02, in 0.10.4:** the docs say what the crate does: free of the window, MIDI and sound, not of the file system (`lib.rs`, `CLAUDE.md`, the guide's figure and its rule). The I/O was not moved into adapters: `Config::from_text`/`to_text` and `Progress::from_text`/`to_text` are the pure halves | code |

## RV-16

| **RV-16** [#75](https://github.com/pKasprowicz/roll-model/issues/75) | Similar names for unrelated concepts (S3, effort M) — **in part 2026-11-02, in 0.10.4:** `control::Control` is `SoundSwitches`, `Action::Score`/`Rudiment` are `BrowseScores`/`BrowseRudiments`, `import::Report` is `ImportReport`, the renderer's `Layout` is `SystemLayout`, `audio::mixer::Command` is `MixerCommand`, the Rudiments tab's `State` is `TabState`. Left: the module `app/controls` (it would move every path in the guide), `analysis::Report`, `controller::State`, `Source`/`Src`, `render::Frame` | code |

## RV-18

| **RV-18** [#77](https://github.com/pKasprowicz/roll-model/issues/77) | Drawing functions mutate domain state (S2, effort M) — **done 2026-11-02, in 0.10.4:** the rudiment picker returns a `Picked` and `apply_picked` changes the state in one place; `remember_tempo` runs once a frame and before a rudiment is replaced; a tab click calls `show_tab` instead of relying on a `sync_source` in `draw`. What still writes while drawing is a widget's own value (the range and tempo sliders, the rename text of the preset header, which lives in the editor's view state): that is the input itself, not a side effect | code |

## RV-19

| **RV-19** [#78](https://github.com/pKasprowicz/roll-model/issues/78) | Boolean and illegal-state soup in the score model (S2, effort M) — **done 2026-11-02, in 0.10.4:** `Dynamic { Normal, Accent, Ghost }`, `Kind { Main, Grace { order: NonZeroU8 } }` and `Stem { Up, Down }` replace the booleans of `ScoreNote`, `RawNote`, `Expected` and `Rest`; `Grade` no longer has `Pending` (`Outcome { Pending, Graded(Grade) }` does); the render side has one colour function (`HitStatus::Graded(Grade)`). The importer now numbers the grace notes of a run backwards from the main note, so an imported drag keeps its two apart (it kept one before) | code |

## RV-20

| **RV-20** [#79](https://github.com/pKasprowicz/roll-model/issues/79) | Units carried in names, not types (S2, effort M to L) — **in part 2026-11-02, in 0.10.4:** `core/src/units.rs` has `Quarters`, `Seconds` and `Millis` (arithmetic only within a unit; `Seconds::millis` and `Millis::secs` are the only conversions). The score model (`ScoreNote.q`, `Measure`, `Rest`), `TempoMap` (`q_to_sec`, `sec_to_q`, `bpm_at`: the only bridge between quarters and seconds), `Hit.t`, `Expected.t`, `NoteResult.dt`, the click track and the take and Listen plans are typed. Left, on purpose or not yet: BPM and gains stay `f64`; the importer's intermediate form (`RawNote` and the parsers), the renderer's pixel geometry and the playback scheduler (`Cue.t`, `Ramp`) stay `f64` and convert with `.0` at the border; `Tolerances` keeps `_ms` `f64` fields because sliders bind to them (`perfect()`, `good()`, `window()` give `Millis`) | code |

## RV-21

| **RV-21** [#80](https://github.com/pKasprowicz/roll-model/issues/80) | Anonymous tuples as domain types (S3, effort S to M) — **in part 2026-11-02, in 0.10.4; more on develop:** named types for `Click` (core, `click_track` and every scheduler input), `ListenKey`, `MetroKey`, `BuiltRudiment`, `TriggerHint`, `ControllerLabel`, `RowClicks`; now also the cymbal parameters of `synth.rs` (`Cluster`, `Ping`, `Wash`, `Wobble`) and the matching candidates of the analysis (`Candidate`). Left: `hands` of the analysis, `TempoMap.points`/`RawMeasure.tempos`, and `pressed` of the splash (all destructured where they are read) | code |

## RV-22

| **RV-22** [#81](https://github.com/pKasprowicz/roll-model/issues/81) | Boolean parameters (S3, effort S) — **done 2026-12-15, on develop (in part in 0.10.4):** enums for `StopReason`, `Window`, `CountIn`, `Direction` and `Opened`; now also `LightKind` (`Led`/`Ring`, for `Light.kind`, `lights_of`, `clear_light`, `light_target`, `is_lit`, `Op::AddLight`/`ClearLight`), separate `Op` variants for asking and keeping (`AskDelete`/`KeepPreset`, `AskDeleteLayer`/`KeepLayer`), `PortAfter` for `choose_preset` and `Clicks` for `click_track`, and `PresetChoice` (`Chosen`/`NoneChosen`) for the controller's top-bar `label`. No boolean parameter of that kind is left | code |

## RV-23

| **RV-23** [#82](https://github.com/pKasprowicz/roll-model/issues/82) | Stringly keys and sentinels (S3, effort S) — **in part 2026-11-02, in 0.10.4:** `Lane::pad_family() -> Option<PadFamily>` (no `100 + lane` sentinel); `RawScore.title: Option<String>` (the parsers no longer write "Untitled", and a score really called Untitled is no longer renamed after its file); the Manage window's `kinds` is keyed by `Action`. Left: paths as `String`s in `layouts`/`recent_files`, `NO_GROUP` and the 32-bit choke mask, `group_lanes` with its `_ =>`, the stale layer index of `editor_layer` | code |

## RV-24

| **RV-24** [#83](https://github.com/pKasprowicz/roll-model/issues/83) | Public fields everywhere in core (S3, effort M) — **in part 2026-11-02:** `Score.measures/notes/rests` and `NoteMap.map` are private; a reader uses `measures()`, `notes()`, `rests()`, a writer builds the score with `Score::from_parts` (which refuses what breaks the rules of `check_invariants`), and a test that needs an invalid or hand-made one uses the doc-hidden `*_mut()`. Left: `Report` and the other structs with about 360 public fields (a mix of raw data, statistics and sentences) | code |

## RV-40

| **RV-40** [#84](https://github.com/pKasprowicz/roll-model/issues/84) | Ranges are defined in three or four places and already disagree (S2, effort M) — **done 2026-11-02, in 0.10.4 (leftovers after 0.10.3, in the next release):** `config::limits` with `Span` (`range`, `clamp`, `unit`, `at`) is the one range of every bounded setting (zoom, count-in, bars per row, metronome BPM, click volume, latency, tolerances, both ramps): the file reader, the sliders and the controller use it; rudiment BPM uses `practice_tempo::BPM_RANGE`; the ladder hover text is built from `CLEAN_TAKE` and `LADDER_STEP`; one `MONITOR_LINES` and one `RESTART_DELAY` | code |

## RV-30

| **RV-30** [#88](https://github.com/pKasprowicz/roll-model/issues/88) | Two schedulers, still (S2, effort L) — **done and verified 2026-12-07, on develop (takes verified by the owner 2026-12-07: three takes on each build with no difference beyond the variation between takes, even clicks, K and Esc during a take, and the MIDI click aligned with the computer's):** calibration (step 1, verified by the owner 2026-11-06) and the count-in and clicks of a take play through the `Player` (a click-only run: `playback::click_cues`, `click_run_options`, a `SoundSwitches` of their own, one pass whatever `passes` says); `metronome.rs` is gone and its helpers (`at`, `wait_until`, `AUDIO_LOOKAHEAD`) are `playback/timing.rs`, `HAS_AUDIO` is `audio::HAS_AUDIO`. The MIDI delay now has one design. Decided with the owner: one commit per step and a hardware check after each, no legacy switch, only the merge (FEAT-7 and recording N passes follow) | code |

## RV-32

| **RV-32** [#90](https://github.com/pKasprowicz/roll-model/issues/90) | Other copies — **in part 2026-11-02, in 0.10.4; more in 0.10.5:** `take_running()` everywhere; `stop_all_sound()` for the take, Listen and metronome block; one `CONNECT_FIRST` text; `Config::set_gain` is the one rule for the default volume; one `stats::median`; the port opening is `find_input`/`find_output` in `midi.rs`, the drum module's messages go through `controller::parse` in a tested `drum_hit`, and the "nothing audible" texts are one `nothing_audible(opts, Heard)` for Listen, the click and an audition (a build without sound says so in all three). Left: the `noise()` test helper, the two resamplers and the `Arc<Vec>`/`Arc<[f32]>` copy (audio path, to do with the hardware checks). The two velocity tables are not duplicates: the click note and the drum notes differ on purpose **The port opening and the drum-module parsing were checked on the V31 (HW-12, 2026-11-06): as expected.** | code |

## RV-50

| **RV-50** [#91](https://github.com/pKasprowicz/roll-model/issues/91) | CD-10 is half done (S3, effort S) — **done 2026-11-02, in 0.10.4, in part:** every problem a sound thread reports is written to `roll-model.log` in the settings folder (`log.rs`, kept at 256 KB, one `.old`), and the screen shows the first with the number of the rest; `load_wav` and `rudiments::parse` already had typed errors by the time of this work. Left as `Result<_, String>`: the audio backend (`open_device`, `build`) and `check_invariants`, whose message is the whole answer | code |

## RV-51

| **RV-51** [#92](https://github.com/pKasprowicz/roll-model/issues/92) | Silent failure as the default (S2, effort S) — **done 2026-11-02, in 0.10.4 (not on hardware):** a sound the engine refused and a MIDI message the port refused are counted and said once per thread (`ErrorLog::play_failed`, `midi_failed`), and a thread that cannot be started says so; the count is not on the Sound readout of Settings. The other `let _ =` are a closed channel, a joined thread or test clean-up | code |

## RV-60

| **RV-60** [#93](https://github.com/pKasprowicz/roll-model/issues/93) | Per-frame recomputation of derived data (S2, effort M) — **in part 2026-11-02, in 0.10.4; more in 0.10.5:** `render::ScoreCache` keeps what is worked out from the score alone (`ScoreDerived`) while `score_gen` stays, and the layout while the width, zoom and options stay (a test counts them); a recording grades the whole take on a new hit and otherwise every 50 ms (`GRADING_INTERVAL`), not every frame; a `Take` keeps what it shows (`Shown`: the played notes and the grades) until a hit or a grading changes it, and the Manage window finds the preset's file once per name and folder (until Refresh) and reads it once while the file looks the same (a test counts the reads). Left: incremental grading (the whole take is still graded again on each new hit) and the deep `cfg != saved_cfg` once a frame (a few microseconds; a dirty flag would need every place that changes the settings) | code |

## RV-61

| **RV-61** [#94](https://github.com/pKasprowicz/roll-model/issues/94) | Blocking work on the UI thread (S3, effort M) — **done 2026-11-06:** the built-in sounds are rendered once per run and shared by every kit (`synth::builtin`, in 0.10.4); the device parts (`ensure_audio`, `watch_controller` and the start-up steps asking the devices on the UI thread) were measured by the owner with and without the devices plugged in (HW-11, CD-13): no difference, so they stay on the UI thread; the `join` of `Player::stop` returns within a few milliseconds because the playback loops check the stop flag (the old `Metronome::stop` is gone) | code |

## RV-70

| **RV-70** [#96](https://github.com/pKasprowicz/roll-model/issues/96) | The Manage window (`editor.rs`) is now the largest file (S2, effort M) — **in part 2026-11-02, in 0.10.4; more in 0.10.5:** `controller::PresetStore` (create, copy, rename, delete, unique names) and `check_name` are in core with tests; the learn, layer-button and detect state is `controls/learner.rs` (`Learner::feed(msg) -> Heard`: one thing waited for at a time instead of three `Option`s, tested without a window); `assignments_body` is split into `layer_rows`, `waiting_banner`, `action_row` and `lights_section`; `editor.rs` has no `use super::*;`. Left: `light_cell` (a long function of its own) and `Op` (`AskDelete(bool)`, `AddLight(Action, bool)`); the file is still the largest, mostly its tests | code |

## RV-72

| **RV-72** [#98](https://github.com/pKasprowicz/roll-model/issues/98) | UI conventions are enforced by prose (S3, effort S) — **in part 2026-11-02, in 0.10.4; more on develop:** `widgets::Slider::new(caption, &mut v, range).suffix(..).step(..).zero_text(..).show(ui)` replaces the 6- and 7-argument functions at all 41 call sites; `widgets::note(ui, text, color)` is the small coloured text (7 places); one test fails when an `egui::Slider` or a hand-made `.small().color(..)` is written outside `widgets.rs`. Left: a test for captioned sliders in a `right_to_left` layout | code |

## RV-82

| **RV-82** [#103](https://github.com/pKasprowicz/roll-model/issues/103) | Missing tests for the failure paths found here — **done 2026-11-02, in 0.10.4:** the failure paths of the review have tests, added with their fixes: a load that arrives on the Rudiments tab (RV-1: `a_file_that_arrives_while_the_rudiments_tab_shows_goes_to_the_score_tab`), settings (RV-2: `settings_files.rs`), a preset that cannot be saved while learning (RV-3: `learning_stops_and_says_so_when_the_preset_cannot_be_saved`), an inconsistent score (RV-5: `finish.rs`) | code |

## RV-85

| **RV-85** [#104](https://github.com/pKasprowicz/roll-model/issues/104) | No formatter, no lint gate (S3, effort S) — **done 2026-11-02, in 0.10.3**: rustfmt (`rustfmt.toml`), clippy clean, both checked by CI on Linux; the manual no longer parses Rust: it reads `docs/manual/rudiments.json`, which `rudiments::catalogue_json` writes (`--example dump_rudiments`) and a core test keeps equal to the catalogue, and its output is byte-identical to before. The developer guide still finds its excerpts by text (`{{code:PATH::TEXT}}`), but CI now builds the site on every push to `develop`, so a rename that loses one fails there and not at the release (RV-85, done 2026-11-02) | code |

## RV-90

| **RV-90** [#105](https://github.com/pKasprowicz/roll-model/issues/105) | `HANDOFF.md` is too large, contradicts itself, and is mandatory reading (S2, effort M) — **done 2026-11-02, in 0.10.4:** `STATUS.md` (one page of what is true now, written from the code), `HANDOFF.md` is the task list only (112 KB to 40 KB), the old file is kept whole in `docs/history/handoff-2026-11-02.md`, `docs/README.md` says which documents are current. The planning documents were not moved (the issues and the guide link to them) | code |
