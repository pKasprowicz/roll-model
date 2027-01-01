# Changelog

> **Made with AI.** This project was created with extensive use of AI (Anthropic's Claude), directed and reviewed by the author. Check anything that matters.

All notable changes are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html); see "Versioning" in the README.

## [Unreleased]

### Changed
- **The controls of the Score and Rudiments tabs are laid out anew.** They stand in groups side by side (*Measures*, *Tempo*, *Passes*, *Sound*) whose sliders line up and grow with the window, two by two in a narrow one, so nothing runs off the right edge any more. Zoom, *follow* and *Layout* are at the right end of the Record row, beside the title of the score, and *Whole score* selects all measures.
- **Unlimited passes is a tick box** beside *passes*; unticking it gives the count back.
- **A *Rudiment* group on the Rudiments tab**: *repeats* (how many times the pattern is played in one pass) and *start with* Right, Left or Alternate (was *lead*). The sticking under the title now follows the chosen hand.
- **Bigger main menu.** The buttons of the top bar are taller and wider with larger text and no dead space between them, so they are easier to hit; in a narrow window they wrap to a second row.
- **The Score, Rudiments and Metronome tabs each have their own settings.** Score and Rudiments keep their own click switch and click volume, count-in (and *in Listen*), passes, tempo ramp, zoom, row layout, *notes* and *follow*; the tempo and measure range were already separate. The metronome has its own click volume. The volume slider left the Sound page of Settings and is next to each tab's other controls. A settings file from before gives all three what was shared. A controller's knobs act on the tab that is open.

### Added
- **A rudiment pass can be set by time**: click the *repeats* button in the *Rudiment* group, which turns it to *time*, and set 15 s to 10 min; the pass gets the whole number of repetitions that comes nearest at the tempo, so its real length (shown in the title of the group) may differ a little. It follows the tempo.
- **A rating for each hand** on rudiments (0-100 and a letter), beside the grade above the score, in the *Hands* table of the Results tab, in the copied report and in the exported page. It follows the written sticking.
- **Tap'n'go between passes**: with *tap'n'go* on and more than one pass, a recording waits after each pass so you can look at it, and a hit on any pad starts the next. A strip above the status line says so; Stop (Esc or R) ends the recording as always.
- **The Results tab keeps a history of the takes** beside the report, of the Score and Rudiments tabs alike, by exercise, the passes of one recording framed together and counted from 0, each take with a small picture of how it went. The exercises and recordings fold away, and a take or a whole recording can be deleted (a second click confirms). Click one to see its report, a chart of every note and extra hit along the time of the take (early above the line, late below) and the measures that were recorded, coloured as they were played. The history lasts until the program is closed (the last 50 takes).
- **Takes are exported as an HTML page with pictures**: tick any number of them for one page that lists them in a side panel, by exercise, with groups that fold and the ratings side by side behind a fold at the top; the page shows the take you pick there, under two tabs: *Recording* (the recorded measures as played, the chart along its time, the feedback) and *Performance* (the figures, the timing distribution, the instruments, the settings, every note and a CSV). It replaces the *Export take as CSV* and *Save report* buttons; *Copy report* stays.
- **Right-click a measure** on the Score tab (and the Rudiments tab) for a menu: *Start here*, *Stop here*, *Only this measure*, *The whole score*.
- **The buzz roll can be recorded** (RUD-2): the multiple bounce roll (rudiment 4) in the Rudiments tab is graded by its first hit, its bounces up to the end of the note count as part of the roll and not as extra hits, and the take says when the roll broke up (a stretch of more than 120 ms without a hit before the note ends); a broken roll scores at most OK. *Record* is no longer switched off for it. The 120 ms is a first guess: it is not tried on a V31 yet.
- **Accent patterns and a tap tempo for the free metronome** (FEAT-2): on the Metronome tab, click a beat circle to make that beat an accent, a normal beat or silent (a small dot: no click on that beat, its subdivisions still sound; a bar can never be all silent). The pattern is saved with the settings (`metro_pattern`). A **Tap tempo (T)** button and the `T` key set the tempo from your taps (a controller's tap button did this already); on the Score and Rudiments tabs `T` sets the practice tempo.

## [0.10.7] - 2026-12-14

A recording can now be **N passes**, and the title bar says which build you are running. The owner's manual checks are now a step-by-step page (`docs/owner-checks.html`) that writes a results file for the repository.

### Added
- **The title bar and the start-up window show which build this is** (and so does the text report of a take): `0.10.6` for the release itself, and for any other build the version of the last release with the commit, for example `0.10.6+3ac9c7e` (`-dirty` after it when files git tracks were changed). So a build that is not from a release tag can be told from the release.
- **Recording N passes** (FEAT-8, FEAT-10): the *passes* box now also counts the takes of a recording. With 3 passes, Record makes three takes one after the other, each with its own count-in (set *count-in bars* to 0 for none), and the status line sums them up at the end (the overall score of each pass and the mean). Stop, R or Esc ends the run and says how many passes were recorded; each pass is a take of its own on the Results tab. *unlimited* records until you stop.

## [0.10.6] - 2026-12-11

The loop switch becomes a **passes** box, a recording sends MIDI clock, the screen stays awake while the program is open, and a take can be saved as a text report. Under the hood, the count-in and clicks of a recording and the calibration now come from the same scheduler as Listen. The MIDI clock is confirmed on a real device; with its Start set to the first beat nothing is sent during the count-in any more.

### Added
- **A text report of a take** (Results tab: *Save report…* and *Copy report*): the settings it was made with, the figures of the Results tab, the percentiles of the offsets, the offsets by instrument, by measure and by third of the take, and every note. For comparing takes made with two builds or two settings.
- **MIDI clock while recording** (FEAT-7): a take sends the clock like Listen does (Start as set in Settings → Sound, with the count-in clocked only when Start is set to go with it, Stop when the take ends), so a device that follows the clock runs at the tempo of the take. Checked on a device: the clock is sent during a recording.
- **The screen stays awake while Roll Model is open** (PLAT-1): playing the drums touches neither the keyboard nor the mouse, so some systems locked the screen or put the display to sleep. On Windows the program now asks the system not to, and lets go when it closes. It is on by default; **Settings → General → Screen** turns it off. Other systems are not tried yet; the switch says so.

### Changed
- With the MIDI clock set to start **at the first beat of the music**, nothing is sent during the count-in any more (the timing clocks of the count-in were sent before Start, and a device such as the V31 ran its metronome from them). With *start with the count-in* it is clocked as before.
- The manual and the Settings hint no longer say that the click note 76 is a wood block on the V31: what a note sounds like depends on the kit, and 76 is only the starting value.
- The count-in and clicks of a recording, and the calibration clicks, are played by the same scheduler as Listen (RV-30), so that the click timing is fixed in one place. Nothing is meant to change: the recording's grading depends on this timing, so it is worth noticing if a take's offsets shift.
- **The *loop* switch is now *passes*** (FEAT-8, FEAT-10): a number from 1 to 99, or *unlimited*, of times Listen goes through the selected measures (or the rudiment) before it stops by itself, and says so on the status line. 1 is what loop off was and unlimited is what loop on was. A count is saved with the settings and remembered, but *unlimited* is not: the program always starts with it off, like the loop switch did; it works the same on the Score and Rudiments tabs. The *loop* key and button go between 1 and unlimited.
- A new controller value, `passes`, steps the number with an encoder or sets it with a fader (bind it with *Learn*). A recording locks it like the other settings of the run. Recording N passes is not there yet.
- The MIDI clock of 0.10.5 is checked on a real device and works (Listen and the Metronome tab); it is no longer marked as untried in the manual.

### Removed
- **The rolling notes under the beat lights on the Metronome tab**, with *Show the notes* and *Match score tempo and bar*: they added nothing to a click track. The `metro_preview` line of an older settings file is ignored.

## [0.10.5] - 2026-11-02

The program can send **MIDI clock** to the MIDI output from Listen and the Metronome tab, so a device that follows an external clock runs at the played tempo; it is not tried on a device yet. The rest is more of the code review of 0.10.1: the take, the metronome, the drum module's MIDI input and Listen are state types of their own with their own tests, the Manage window's Learn is a state machine tested without a window, and a few per-frame costs are gone.

### Added
- **MIDI clock to the MIDI output** (FEAT-6): 24 timing clocks to a quarter note with Start and Stop, from Listen and the Metronome tab, so a device that follows an external clock runs at the played tempo. Off by default; Settings → Sound. Takes do not send it yet, and it is not tried on a device yet.

### Changed
- The message when nothing is switched on to be heard is one text for Listen, the metronome and the instrument audition.

## [0.10.4] - 2026-11-02

More of the code review of 0.10.1. Your best clean tempos now live in their own file, `progress.txt`, and the sound threads' problems are written to `roll-model.log`. The on-screen buttons follow the same rules as the keys and the controller, settings numbers stay inside the ranges the screen offers, the metronome subdivision is saved by name, and an imported drag keeps both of its grace notes. Under the surface: quarter notes, seconds and milliseconds are types, one scoring model holds every grading number, and the score view no longer recomputes its notation on every frame.


### Changed
- The best clean tempo of each rudiment is kept in its own file, `progress.txt`, beside the settings and no longer in them (RV-71); the ones in an older settings file are moved at the first start.
- The metronome subdivision is saved by name (`metro_sub = triplets`) and not by its position in a list (RV-41); a settings file from an earlier version, with the number, is still read.
- **The on-screen buttons Record, Stop, Listen, click, notes, loop and the metronome Start/Stop follow the same rules as the keys and the controller** (RV-12): while a take records, the tempo, range and mode buttons refuse with "Locked while a take is recording." or do nothing, as the keys did; the metronome Start button no longer ends a recording.
- The ramp settings in the settings file are kept in the ranges of their sliders (RV-40); the ladder tooltip takes its numbers from the code.

### Fixed
- **The two grace notes of a drag in an imported MusicXML file keep their places** before the main note (RV-19): both were read as the one right before it, and the second was dropped as a duplicate.

### Added
- Problems the sound threads report are kept in `roll-model.log` in the settings folder, and the screen says how many more there were than the one it shows (RV-50).

## [0.10.3] - 2026-11-02

Housekeeping from the code review of 0.10.1, with a few behaviour fixes. The keys R, L, M, K and Esc now behave exactly like the controller buttons, a file whose import would give an inconsistent score is refused with a message, the CSV of a take quotes its fields, the drum MIDI queue is capped, and numbers in a hand-edited settings file are kept inside the ranges the screen offers. Under the surface, the program's state per source, the tempo with its unit, the grading constants and the ranges each have one definition.

### Changed
- **The keys R, L, M, K and Esc do what the matching controller buttons do**, through the same code (RV-12): R pressed during a recording stops it, as the Record button does; R and L without a score say "Open a score first."; Esc always stops.

### Fixed
- **A file whose import would produce an inconsistent score is refused with a message** instead of being opened and failing later (RV-5); the check ran only in test builds before.
- **The CSV of a take quotes its fields** (RV-9): a printed measure number with a comma or a quote no longer breaks the rows.
- **The drum MIDI queue is capped** like the controller's (RV-7), and a thread that panicked while holding a MIDI or sound queue no longer silences it or is reported as a full queue (RV-8).
- **Numbers in the settings file are kept in the range the screen offers** (RV-40): a hand-edited file can no longer give a negative tolerance, a click volume of 1e30 or 12 bars per row.

## [0.10.2] - 2026-11-01

Four fixes from the code review of 0.10.1. A big file that finishes loading while the Rudiments tab is open now goes to the Score tab instead of replacing the rudiment, settings are saved whole and no longer written on every frame (and a damaged settings file is kept and reported instead of silently replaced by the defaults), and the controller editor no longer reports a failed save as success or writes the preset file on every step of a drag.

### Fixed
- **A score that finished loading in the background while the Rudiments tab was open ended up as the rudiment** and the Score tab showed nothing (RV-1, a defect of 0.10.1). It now goes to the Score tab whichever tab is open, and waits while a recording or Listen is running.
- **Settings are written whole and not every frame** (RV-2). The file is written beside itself and moved into place, so a crash or a full disk cannot leave half a file; changes are written half a second after the last one and when the window closes, not 60 times a second while a slider moves. A settings file that cannot be read, or is not text, is kept as `config.txt.bad` and the user is told, instead of being replaced by the defaults without a word.
- **Learning a controller button says so when the preset cannot be saved** (RV-3). It no longer shows the control as bound and moves on to the next action, a layer is announced as deleted only when it was, and a failed encoder reading is reported.
- **A controller light dragged in the Manage window is written once, when the drag ends** (RV-4), not read, parsed and written on every frame of it; presets are also written whole.

## [0.10.1] - 2026-11-01

Big score files no longer freeze the window while they load. Nothing else changes for users; behind the scenes the importer gained a test for drum exports that name one instrument and no General MIDI numbers (the shape Sibelius is said to write).

### Changed
- **A score file over 1 MiB is read on another thread**, so a big file does not freeze the window while it loads; the status line says "Loading…" until it is there (task IMP-8). Smaller files, which is every real score so far, load at once as before.

## [0.10.0] - 2026-11-01

MIDI files open as scores. Drop a `.mid` file on the window and its drum notes are laid out on bars and a grid, with accents and ghost notes read from the velocities; a new MIDI import menu beside Layout changes the grid, the offset and where the first bar starts. Behind it the file opening was rebuilt as a pipeline that a further format can join, files from Guitar Pro, MuseScore, Sibelius, Finale and Dorico now say to export MusicXML, and MusicXML measure repeats are no longer empty bars.

### Added
- **MIDI files (`.mid`, `.midi`) open as scores** (tasks IMP-3, IMP-4). The drum notes come from channel 10, else from a track named like a drum part, else from a channel that looks like drums; tempo changes and time signatures are kept. Every beat gets the coarsest grid that fits its notes (eighths, sixteenths, triplets), after a constant offset of the recording is removed; notes of one instrument that land on one place are merged and counted; accents and ghost notes come from the velocity relative to each instrument's median; a warning says when the notes fall between grid points (a recording made without a click). Tried on the 1150 files of the Groove MIDI Dataset and 15 CC0 songs: all open. Roland's edge keys 22, 26 and 58 are known.
- **A MIDI import menu beside Layout** (task IMP-6) changes the grid (auto, 1/8, 1/16, triplets, 1/32), the offset removal, the accent and ghost thresholds and *first bar starts at beat* (a short first bar for a pickup or a count-in; the notes do not move), and reads the file again at once, keeping the selected bars. The status line says how the file was laid out.
- **`examples/basic_rock_beat.mid`**, the same groove as the MusicXML sample, written by the test code; the two import to the same score.
- **MusicXML measure repeats** (the "simile" sign, one bar or several at a time) play and draw the music they repeat instead of empty bars.

### Changed
- **Opening a file goes through a new import pipeline** (`core/src/import/`: find the format, unpack, read into a neutral form, build the score), the groundwork for more formats (task IMP-1). MusicXML scores read as before; the tests of the MusicXML import now compare whole scores with stored snapshots.
- **A file that is not a score says so instead of failing in the XML parser**, and a Guitar Pro, MuseScore, Sibelius, Finale or Dorico file says to export the score as MusicXML. A file larger than 64 MiB, or one that unrolls to more than 20,000 measures or 500,000 notes, is refused instead of read.
- **Open score…** replaces *Open MusicXML…*; the open dialog, the Home text and the manual say that MIDI opens too.
- **The metronome clicks only the beats of a short bar** (a pickup), not a whole bar of them.

## [0.9.0] - 2026-10-31

Latency work on Windows, mostly honest numbers and a picture that follows the sound: the playhead, beat lights and count-in are drawn where the sound is heard, a MIDI click that also sounds through the computer is sent later by the same delay, and the Sound page says "at least" and adds Windows' 22 ms buffer. The manual has a quick-start guide that picks your settings by how you hear the click, and each GitHub release page now opens with a short summary taken from this file.

### Changed
- **The Sound page adds Windows' 22 ms buffer to the driver's delay and says "at least"** (10 + 22 = 32 ms where one machine measured 45 ms end to end), and shows the calibrated latency beside it.
- **The playhead, the beat lights and the count-in are drawn where the sound is heard** when it comes through the computer: the calibrated latency later than the click was scheduled (at most 150 ms; not when the latency is from an earlier engine or negative). Before, they ran about one output delay ahead of the sound. Grading is unchanged. New setting `sync_display` (Settings → Timing → Picture and MIDI click), on by default.
- **A MIDI click or MIDI drums that also sound through the computer are sent later by the same delay**, so the two are heard together (for example a V31 that plays both its USB audio and the MIDI note). A sound that goes only to MIDI is not moved, and the calibration clicks are not either. Tried with a V31 (USB audio and MIDI into its headphones): after Calibrate the two were heard together.

### Added
- **Each GitHub release page opens with a short summary**: the paragraph under the version's heading in this file, then a link to that version's section (`tools/release_notes.py`, run by `release.yml`).
- **The manual has a quick-start guide to the settings** ("Setting up: pick your scenario"): a decision tree by how you hear the click (the module's headphones by MIDI or by USB audio, the computer's output, no kit), the settings of each scenario, and the last steps (calibrate, try a score, when to calibrate again).
- **`examples/audio_latency.rs`** measures the whole delay from the program's `play` instant to the sound at an input wired to the output (task AUD-10, experiment E3), with the program's own engine code. On the first machine: 45.2 ms, steady to 0.01 ms, against the 10 ms the driver reports.

## [0.8.0] - 2026-10-30

A new audio engine: the click and the built-in drums start at an exact moment of one output stream that stays open, instead of at the next audio callback, so their timing no longer wobbles by up to 10 ms. **Run Settings → Timing → Calibrate again after updating.** Covered by unit tests (271), and measured by loopback recording on two Windows machines. Unplugging the output, a missing named output, changing the Windows default output and a long looping Listen with a tempo ramp (up to 300 %) were tried by hand; Listen was listened to on the new engine (the cymbals and the WAV override were not judged). Not tried: a real V31 and controllers, and audio output on Linux and macOS.

### Changed
- **Clicks and the built-in drums start at an exact moment** (a new audio engine in place of rodio): sounds are handed to one output stream that stays open, about 30 ms ahead, and start at the very frame that matches their time instead of at the next audio callback. Measured by recording the output (WASAPI loopback): on the development machine (Windows 11, Realtek output) the onsets of a metronome at 240 BPM in sixteenths used to flip between two positions 10 ms apart and now stay put (0.04-0.06 ms per place in the bar, 1.1 ms at the very worst, which comes from the sound card's effects), and the clicks are spaced evenly (62.5 ms) where they used to alternate between 60 and 70 ms; on a second machine with a USB audio interface the widest spread is 0.02 ms. The average delay drops by about 5 ms (an estimate); the rest of the delay is the operating system's shared mode and is not in the program's hands. The sound output setting (`audio_output`) is unchanged; the first sound opens the output, later ones do not open it again. **Run Settings → Timing → Calibrate again**: the delay of the click changed with the engine.
- **Settings → Sound shows the open output** (its name, rate, the delay the driver reports, and how many sounds came too late, by how much at worst, or were dropped) and says that Bluetooth audio cannot be used for timing.
- **Settings → Timing says when the latency compensation is from an earlier audio engine** (new setting `latency_engine`, written by Calibrate and when the slider is moved), with a *Keep this value* button. A file from an earlier version has no engine recorded, so a calibrated latency shows the note once.
- **The sound output library is cpal 0.17** (rodio is gone); a stream that fails (for example an unplugged device) is opened again at the next start, and so is the output when *System default* is chosen and the default output in Windows has changed since the last start.

### Added
- **The developer guide has a chapter on the audio system**: where audio latency comes from (constant delay against jitter), the time model, the threads and the data between them, one sound's path through the engine, and how the engine is tested and measured; the data flow figure and a thread inventory are new.
- **`tools/audio_baseline.ps1` and `examples/audio_probe.rs`** measure the timing of the output from outside: they record the default output by loopback and report the spread of each sound start in a metronome bar.

## [0.7.3] - 2026-10-30

The score is drawn like a drum part: beams, flags, tuplet brackets and the rests a file prints. A bar that ends with a pause now ends its row. Covered by unit and integration tests (231); the notation, the rests, the row breaks and the zoom slider were looked at in the running app with the sample and with a real score. The manual and the developer guide are published online with this release (the first deployment of the GitHub Pages workflow). Nothing in the controller, tempo ramp and layer work of 0.7.2 has been tried on a device yet.

### Changed
- **The zoom slider is greyed out while *bars per row* is fixed**, with a hint on hover: with a fixed count the bars fill the width, so the zoom had no effect and the slider looked broken. Set *bars per row* to *auto* to use it.

### Added
- **A bar that ends with a pause ends its row** (Layout menu → *new row after a pause*, on by default; setting `break_at_pause`): when the last rest of a bar runs to the barline and no note in any voice starts during it, the score goes on in the next row. A rest under notes of another voice, like the feet's rest under the hands in the sample, is not a pause. The break wins over *bars per row*: after a pause a new row starts and the bars are counted from there (*start a row at bar* still applies to the part of the score it falls in). Covered by a test and looked at in the running app.
- **The user manual and the developer guide are published online** on GitHub Pages (<https://pkasprowicz.github.io/roll-model/>), behind a start page that links to both. They are the same files as before and are still in every release archive and attached to every release.
- **The score is drawn with beams, flags and tuplet brackets**: eighths and shorter notes of a beat are joined by beams (hands and feet separately, as two voices; a dotted quarter in 6/8, 9/8 and 12/8), a note alone on an off-beat has flags, and triplets, sextuplets and quintuplets have a bracket with its number. Everything is worked out from where the notes fall in the beat (`core/src/notation.rs`), because the score keeps no note lengths: a note counts as lasting until the next one of its voice. The metronome's rolling staff has none of this. Looked at in the running app (beams, flags, brackets).
- **Rests the file prints are drawn** on the Score tab: the hands' voice high and the feet's low when the score has both, else in the middle; a bar's rest is a whole rest in the middle of the bar; a rest that would sit on a note head moves away from the middle of the staff until it is clear; rests the file hides are not drawn. Looked at in the running app. Scores made by the program (rudiments) have none.

## [0.7.2] - 2026-10-30

Editing controller presets gets much further (layers, lights and rings, finding how an encoder counts), Listen and the metronome can ramp the tempo, each score remembers its row layout, and the playhead no longer jumps at a barline. Covered by unit and integration tests; the playhead fix was watched in the running app. The tempo ramp (not listened to), the layer, light and Detect editing (simulated messages only, no real controller) and the layouts were not tried on devices.

### Fixed
- **The playhead of the score no longer jumps over a barline**: each bar has a padding at both ends, so the first note of the next bar is about 24 pixels further on than the end of the bar before; the playhead used to cover that distance in one step at the barline. It now speeds up during the last stretch of the bar and arrives at the next bar's first note on time. (Only where the next bar is in the same row.)

### Added
- **The Manage window can find out how an endless encoder counts**: *Detect* next to the kind of a value (turn the encoder four clicks to the right, then four to the left) chooses *mackie*, *twos*, *offset* or *signbit2* by itself, or says that it could not tell.
- **Lights and rings can be added and edited in the Manage window**: the new *Lights and rings* section lists the actions that have a control; *Add light* / *Add ring* put one on that control, and the note or cc number and the on/off values can be changed (colours of a pad, for example).
- **Layers can be created and deleted in the Manage window**: *Add layer…* asks for a name and the button of the device that switches to it (a button that already does something is refused), *Delete layer* removes a layer with what is assigned on it.
- **A tempo ramp for Listen and the metronome**: with *loop* on, *ramp +* on the Score tab raises Listen's tempo by that many per cent of the written tempo every few passes; the Metronome tab's *faster by* does the same in BPM every few bars. Both stop at three times the starting tempo, are off by default, and take effect at the next start. The player squeezes the later passes in one go, without a gap; the playhead, the position label (which now shows the tempo in force), the beat lights and the rolling staff follow it.
- **Each score remembers its row layout** (bars per row and the bar that starts a row, in the Layout menu of the Score tab): open the score again and its rows are as you left them. The last 30 scores are kept; a score never laid out keeps the settings on screen.

## [0.7.1] - 2026-10-30

A small release: Listen can start without the count-in, the shortcuts work again after Tab or a click on a button, the splash shows how long each start-up step took, and the code was restructured (no change in behaviour): the part that needs no window, MIDI port or sound card is now a crate of its own, `core/`. Covered by unit and integration tests (209); the shortcut fix and the splash times were not tried with a real keyboard or devices.

### Added
- **Listen can start without the count-in**: the *in Listen* box next to *count-in bars* on the Score tab (setting `listen_count_in`, on by default). A recording always has the count-in.

### Fixed
- **Shortcuts work after Tab or a click on a button or slider**: `R`, `L`, `K`, `M`, `Esc` and the keyboard pads were ignored while any widget had the keyboard focus; now only typing in a text box (or a slider's value box) stops them.

### Changed
- **The splash shows how long each start-up step took** (for example `Found 3 MIDI inputs and 2 MIDI outputs · 41 ms`), so slow drivers and devices can be seen at a glance.
- **For developers: the code is split into two crates** in a Cargo workspace (`roll-model`, the application, and `roll-model-core` in `core/`, with the scores, grading, rudiments, controller presets and settings), the large files `app.rs`, `controller.rs` and `app/controls.rs` are folders of smaller modules, errors are typed, the settings keys and the controller actions are tables, and the settings folder is an injected value so no test can touch a user's files. `cargo build` and `cargo test` cover both crates. The developer guide is brought up to date.
- **A funding link**: the repository has a *Sponsor* button (`.github/FUNDING.yml`) and a README section, and the notes of a `vX.Y.Z` release carry the link too. The program itself is unchanged by it.

## [0.7.0] - 2026-10-29

A start-up splash, a start trigger, help pictures of controllers, presets for four more MIDI controllers, and a window for managing controller presets and teaching a controller by pressing its controls. The default controller is now the X-Touch Mini, and the presets of both X-Touch controllers changed (see below). Covered by unit tests (201); the splash, the help pictures and the Manage window were looked at in the running app. Not yet tried with a real V31, a real controller (Mackie or generic: the generic presets are from memory), or by ear.

### Changed
- **Presets are managed in one window**: the *Manage* button next to the preset selector on Settings → Controller opens a window with the list of all presets on the left (grouped as Mackie Control and Generic MIDI; a click chooses a preset), *Add*, *Copy* and *Delete…* under the list (Delete asks again; built-in presets can be neither renamed nor deleted), and the chosen preset's name (renaming) and assignments editor on the right. The Assignments and Your own presets sections of the page are gone.
- **Controller page**: the description is brought up to date (two kinds of preset, learning), every preset now says what it speaks, **Mackie Control** or **Generic MIDI** (new `kind` line in preset files; older files count as Mackie if they have layers or lights, otherwise as MIDI), the preset list is grouped by kind and the page and the help screen show it, and the assignments editor opens in a **window of its own** (*Edit assignments…*) instead of in the page. Rings of a MIDI preset show a plain value 0 to 127 unless `scale=` says otherwise.
- **X-Touch Mini, layer A**: the bottom row now does what is printed beside its buttons: rewind = range back, fast forward = range forward, LOOP = loop, stop = stop, play = listen, record = record (before, those buttons were range forward, tap tempo, tempo −, tempo +, discard take and Shift). The actions that had to move: Shift is the first button of the top row, Tempo −5 % and +5 % the second and third, Tap tempo the fifth, Loop worst bar and Discard take the first two of the bottom row; Click, Notes, Metronome and Next tab stay where they were. The lights moved with their buttons. A copy of the old preset in your `controllers` folder keeps working as before.
- **X-Touch Compact preset** reworked to fit the real device (seen on a photograph): Shift, Click, Notes, Metronome, Tap tempo, Loop worst bar, Discard take and Next tab are now the eight SELECT buttons under the faders (notes 24-31, left to right) instead of notes the Compact does not seem to have (84, 85, 87, 88, 89, 54, 47, 70), and the jog wheel line (cc 60) is gone, as the Compact has no jog wheel. The lights of Shift, Click, Notes and Metronome moved with them. A copy of the old preset in your `controllers` folder keeps working as before.
- The **Behringer X-Touch Mini** is the default controller: the program looks for it (and connects when it is plugged in) until you choose another preset or *— none —* on Settings → Controller. A settings file that already names a preset, or none, is not changed.

### Added
- **Help picture for every controller**: the controller help screen draws a picture of any preset that has no drawn layout (the generic built-in presets and the ones you teach), made from its controls: knobs and encoders on top, then faders, then buttons, each group in order of message number, with what every control does on the chosen layer. Layer buttons are included. It does not show where the controls are on the device.
- **Teach a controller by pressing its controls** (in the *Manage* window): *Add* makes an empty preset for the port, *Copy* an editable copy of any preset, and every action has a *Learn* button (press or turn the control on the device; the program can go on to the next action by itself). Knobs and faders can be absolute or relative with any of the encodings, a control can be limited to the MIDI channel it sends on, a control taken from another action is reported, and every change is written to the preset file in the `controllers` folder at once and takes effect without reconnecting. Built-in presets are never edited. Editing writes the preset afresh, so the comments of a copied preset are lost.
- **Controller presets can describe non-Mackie devices**: `ch N` limits a `bind` line to one MIDI channel (a line for the channel wins over one for any channel, and the same note on two channels is two controls); `rel` takes an encoding, `mackie` (default), `twos`, `offset` or `signbit2`, for endless encoders that count differently; a `led` line takes `on=` and `off=` values and `ch N` (colour pads, other channels) and a `ring` line `scale=N` for a plain value instead of Mackie ring values. Lines without the new words behave as before, so the existing presets did not change.
- **Presets for four generic MIDI controllers** (not Mackie Control): Novation Launch Control XL, Korg nanoKONTROL2 (in CC mode), Akai MPK Mini and Arturia BeatStep. Knobs and faders are absolute (they take over once they reach the current value) and buttons are plain notes or cc, mapped to the transport, tempo, measures, volumes and the mixer. They were written from memory of the devices' tables and are **not verified**: a web search confirmed only a few numbers. Copy one to the `controllers` folder and change it, or check it with the monitor. They have no layers, lights or picture (the help screen lists their controls).
- **Controller help screen**: click the controller indicator at the top right of the window (the green or red *⏺ controller* label) to open a picture of the controller with what each control does on the chosen layer, drawn as vectors: the eight encoders with their LED rings and pushes, the two rows of buttons (a green dot where the light follows the program), the fader and the LAYER buttons. Hover a control for what it does and which message it sends; choose the layer with A and B (or the drawn LAYER buttons). It also opens when the controller is not connected. There is a picture of the Behringer X-Touch Mini (drawn from a photograph, with its two layers, the fader, the MC MODE lamp, the LAYER buttons and the symbols printed beside the bottom row) and of the X-Touch Compact (also from a photograph: eight encoders over three rows of strip buttons, nine faders with a row of buttons under them, eight more encoders, six transport buttons and the two LAYER buttons); other controllers get the list of their controls. The Mini's picture is a little taller than the device, to leave room for the labels. Bindings of a preset that the picture has no place for are listed under it.
- **Start-up splash**: a small window of its own opens in the middle of the main window at once, with the name, version and copyright, and says what the program is doing while it starts (reading the settings, looking for MIDI ports, connecting the drum module and the controller, listing the sound outputs, opening a score given on the command line), listing what each step found. A drum module or controller that is not there shows in amber. The splash stays open when the program is ready, so that it can be read, and closes at the first key or mouse button pressed in the program (not in the first 0.6 s after the start-up, and the key that closes it is not used as a shortcut). Before, the main window stayed hidden until all of this was done, and listing the sound outputs alone took a third of a second or more.
- **Start trigger**: two drum hits in a row start a recording on the Score and Rudiments tabs, so you can begin a take with sticks in your hands. Switch it on and choose the first and the second instrument (or *Learn* them by hitting the pads) on Settings → MIDI input. The second hit must come within 0.5 s of the first with nothing played in between. The trigger hits are not part of the take, and the trigger is off while a take records and on other tabs. A hint under the score shows the pair and when it is waiting for the second hit. New settings keys `trigger_enabled`, `trigger_first`, `trigger_second`.

## [0.6.0] - 2026-10-26

Rudiments, a hardware controller, a new licence, and a user manual and developer guide in every release. Covered by unit tests (132); the Rudiments tab was looked at in the running app for two rudiments. Not yet tried with a real V31, a real controller, or by ear.

### Changed
- The grey helper texts (the small text style) are half as big again.
- Releases now include `LICENSE` and **`THIRD_PARTY_NOTICES.txt`**, the licence texts and copyright notices of all libraries and bundled fonts, as their licences require for binary copies. The README and manual say that the product names they mention are trademarks of their owners.
- The licence is now the **PolyForm Noncommercial License 1.0.0** (file `LICENSE`): free for any noncommercial purpose, no commercial use. Earlier releases stay under MIT.

### Added
- A **developer guide** (`roll-model-developer-guide.html`) in the same format as the user manual: architecture, concepts, threads and real time, the controller and rudiment subsystems, Rust constructs, extension points and seven tutorials. Its code excerpts are extracted from the source at build time. Built during the release and included in both archives and as a release file; build it locally with `python3 tools/build_devguide.py`.
- **Rudiments tab** between Score and Metronome: the 40 PAS international drum rudiments (rolls, diddles, flams, drags; the original NARD Standard 26 are marked). Pick one from the list (family groups, search, "original 26 only") or with Prev/Next, repeat it with the *repeats* slider instead of choosing measures, choose which hand leads (right, left, alternating), and Listen, Record, count in, click and loop as on the Score tab. The rudiment is drawn on the usual two staves with the sticking (R and L, the grace notes of flams and drags as small letters) under the notes. The tempo is in BPM and remembered per rudiment. The multiple bounce (buzz) roll can only be listened to. The catalogue and where it comes from are in `docs/rudiments.md`.
- Grading of rudiments: the hit window follows the spacing of the notes (45 % of the gap to the neighbours, not less than the "perfect" tolerance), the Results tab has a **Hands** table, and the feedback says when one hand is late or softer than the other. A drag's two grace notes are expected at different times before the main note.
- A take of a whole rudiment that scores 85 or better is a *clean take*: its tempo becomes the rudiment's **best clean tempo**, shown with the rudiment and in the list. A **ladder** switch raises the tempo by 5 BPM after each clean take.
- Controller: with a rudiment, encoder 2 sets the repeats, encoder 3 the lead, encoder 8 browses the rudiments, range back/forward step through them and the tempo controls are in BPM. No change to the presets is needed. New preset names: buttons `prev_rudiment`, `next_rudiment`; values `repeats`, `lead`; `rudiment` (only turned). Next tab includes the Rudiments tab.
- New settings keys `rudiment`, `rudiment_repeats`, `rudiment_nard_only`, `rudiment_ladder`, `rudiment_bpm.N`, `rudiment_best.N`.
- The Home tab has a button that opens the Rudiments tab.
- An extensive **user manual** (`roll-model-manual.html`, one self-contained page with contents, diagrams and a searchable reference of the 40 rudiments) is built during the release and included in both archives and as a release file. Build it locally with `python3 tools/build_manual.py`.
- Hardware controller support for Mackie Control surfaces, with built-in presets for the **Behringer X-Touch Mini** (MC mode, two layers switched by the program) and **X-Touch Compact**: record, listen, stop, click, loop, notes, metronome and tab switching, tap tempo, tempo and measure range on encoders and a fader, "loop the worst bar" of the last take, browsing and opening recent scores, and the instrument mixer (volume, mute, solo, play) on eight instrument groups. Lights and LED rings follow the application. Shift (held) makes encoder turns five times as large. A fader takes over only once it reaches the current value.
- **Settings → Controller**: choose the preset and port, see what each control is bound to, watch the incoming messages, and copy a built-in preset as a start for your own.
- A controller that is plugged in after the program started connects by itself, and one that is pulled out is let go of.
- Your own controller presets: text files in the `controllers` folder next to the settings file, listed with the built-in ones. New settings keys `controller_preset` and `controller_port`.
- The X-Touch Mini preset is written from the Mackie Control table as remembered and has not been tried on the device; the Compact preset follows the standard Mackie Control numbers and is untested.

## [0.5.0] - 2026-10-26

The application is renamed Roll Model, and gets a Home tab, a rolling score preview on the Metronome tab and hi-hat pedal (CC#4) support. Covered by unit tests; the new screens were not looked at in the running app and the V31 has still not been connected.

### Added
- The Metronome tab shows the loaded score as a rolling staff: the practice range of the Score tab repeats, its notes scroll past a fixed line at the metronome's tempo, and the first note arrives with the first beat. With no score loaded it shows the metronome's own bar (accent, beats, subdivisions in brackets). A switch hides it, and "Match score tempo and bar" sets the metronome to the score's tempo and bar length so the click lines up with the bars.
- Hi-hat pedal (CC#4) is read: a stick hit on the closed or open hi-hat note is closed when the pedal is at least three quarters of the way to the "value when closed" and open otherwise. The value is a setting (Settings → MIDI input, default 127) for pedals that never report the full 0-127 range. The monitor shows the pedal value next to each hit.

### Changed
- The application is now called **Roll Model** (window title, binary `roll-model`, release archives, MIDI client names). The settings folder moved from `DrumTutor` to `RollModel` (`drum-tutor` to `roll-model` on Linux): on first start the old folder is copied across, including the `sounds` folder, and is left in place.
- The **Score** tab is greyed out until a score is loaded, and the app starts on **Home**.
- A **Home** tab shows the welcome panel with the recent scores at any time, not only while no score is open.

### Fixed
- The first beat light on the Metronome tab is no longer clipped at its left edge.

## [0.4.1] - 2026-10-25

### Fixed
- The system default sound output is always listed in the output choices, even where the host (for example ALSA on Linux without a sound card) does not enumerate it.

## [0.4.0] - 2026-10-25

Live controls for playback, a click track and metronome, an audio output setting, a configurable score layout and an instrument mixer. Tested on Windows (`x86_64-pc-windows-gnu`, Rust 1.99.1) with unit tests and by measuring the app's sound output; the new cymbals have not been judged by ear and the V31 has still not been connected.

### Added
- The click can be switched on and off at any time, while Listen plays or a take records (checkbox or key `K`). The count-in always sounds.
- Listen has **notes** and **loop** switches: notes off plays a click track of the selected measures, loop repeats them until stopped. A label shows the bar and beat (or the count-in). Changing the range or tempo while it plays restarts it after a moment.
- Metronome tab: a click track without a score (tempo, beats per bar, subdivision, volume, one light per beat), started with `M`.
- Audio output device setting (Settings → Sound), with a fall back to the system default and a message when the chosen device is missing.
- Score layout: *Layout* button with bars per row (auto or 1–8) and a bar that must start a row. A fixed count gives every bar the same width; if that many do not fit, fewer are shown and a note says so.
- Instrument mixer (Settings → Sound): volume, mute and solo per instrument, live while playing, and a button that plays one instrument. WAV files named after an instrument (`Kick.wav`, …) in the `sounds` folder next to the settings file replace the built-in sound.
- An open hi-hat is cut off by a closed or pedal hi-hat.

### Changed
- The cymbals (crashes, china, splash, ride) are rebuilt as dense inharmonic washes. The old ride was a low bell and the crashes were close to white noise; tests now guard their spectrum. Not yet judged by ear.
- New settings keys: `audio_output`, `bars_per_row`, `layout_align_bar`, `gain.<Lane>`, `mute.<Lane>`, `metro_bpm`, `metro_beats`, `metro_sub`.

## [0.3.0] - 2026-10-24

A round of UI tidying. Tested on Windows (`x86_64-pc-windows-gnu`, Rust 1.99.1). The mouse-wheel tuning is covered by headless egui tests but has not been tried with a physical wheel.

### Added
- Welcome panel, shown while no score is open: an open button and the last ten scores opened (click to open, `×` to remove, "Clear list"). Missing files are greyed out. The list is kept in the settings file (`recent` lines).
- Every slider follows the mouse wheel: hover it and scroll to change the value by one step per notch. The wheel is not passed on, so a scrolling page stays put while a slider is tuned.

### Changed
- Settings are split into four pages: MIDI input, Timing, Sound and General. The MIDI output port now has its own section on the Sound page, shared by the metronome and Listen.
- The controls above the score are bigger (text, buttons, check boxes, slider rails and handles) and arranged in three rows: Record/Listen with zoom and follow, the measure range, and tempo/click/count-in.
- Slider captions come before the slider (`from [slider]`, `to [slider]`, `tempo [slider]`, …) everywhere, instead of after it. Combo boxes too.
- Percent and millisecond sliders show only the decimals their step needs ("100%", not "100.0%").

## [0.2.0] - 2026-10-24

Adds playback of the loaded score. Built and tested on Windows (`x86_64-pc-windows-gnu`, Rust 1.99.1); the synthesised drum sounds have not been judged by ear, and the V31 has still not been connected.

### Added
- **Listen** (button on the Score tab, key `L`): plays the selected measures at the practice tempo, with the count-in and click of a take, so the part can be heard before it is played. A playhead follows along; `L` or `Esc` stops it at once.
- Built-in software drum kit for Listen, so no samples or hardware are needed. Accents, ghost notes and grace notes are played with different loudness.
- Listen can also send the notes to a MIDI output (the V31's own sounds, or any GM synth) on a configurable channel, using the standard note of each instrument or the one mapped in Settings.
- New settings: `playback_audio`, `playback_volume`, `playback_midi`, `playback_channel` (Settings → Listening). Settings files from 0.1.0 load unchanged.

## [0.1.0] - 2026-10-24

First tagged version. Built and smoke-tested on Windows (`x86_64-pc-windows-gnu`, Rust 1.99.1); never run with a real Roland V31.

### Added
- MusicXML drum score import (`.musicxml`, `.xml`, `.mxl`): voices, chords, tempo and time-signature changes, repeats with voltas, ties, accents, ghost and grace notes.
- Score tab: score staff with a "You" staff under it on the same time axis, measure-range selection, practice tempo, count-in and metronome, per-note grade colours.
- MIDI input from a Roland V31 (midir) with a configurable and learnable pad map, a MIDI monitor, and an optional computer-keyboard pad input for testing.
- Grading: matching of played hits to score notes, accuracy, timing, extra/missed/wrong-pad counts, dynamics, feedback text, letter grade and overall score.
- Results tab: metrics, timing histogram, per-instrument table, session history and CSV export of a take.
- Settings: latency compensation with calibration, grading tolerances, metronome through the sound card (`audio` feature) and/or MIDI out; settings are saved automatically.
