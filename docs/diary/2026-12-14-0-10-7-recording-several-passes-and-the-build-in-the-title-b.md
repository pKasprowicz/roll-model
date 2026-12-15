---
title: 0.10.7: recording several passes, and the build in the title bar
date: 2026-12-14
summary: A recording can be N passes, the title bar names the build, and the count-in no longer starts the V31's metronome early (0.10.6 and 0.10.7).
issues: 110, 111, 113, 115
---
Two releases since the last entry: 0.10.6 on 11 December and 0.10.7 on 14 December. The headline is that a recording can now be several passes, and that the program tells you which build you are running.

## Passes, for listening and for recording

The old *loop* switch is now a **passes** box: a number from 1 to 99, or *unlimited*. In Listen it plays the selected measures or the rudiment that many times and then stops by itself, saying so on the status line. I checked it and it does what it says (#111, #113).

In 0.10.7 the same box counts the takes of a **recording**. With 3 passes, Record makes three takes one after the other, each with its own count-in (set *count-in bars* to 0 for none), and at the end the status line gives the overall score of each pass and the mean. Stop, `R` or `Esc` ends the run and says how many passes were recorded; every pass is a take of its own on the Results tab.

> Recording several passes is built and tested against a fake output, but I have not run it on the V31 yet. Until I have, treat it as untried.

## The count-in and the MIDI clock

With the MIDI clock set to start at the first beat of the music, the V31 no longer runs its own metronome during the count-in: nothing is sent until the first beat. I checked it on the V31 on 14 December: silent during the count-in, starts on the first beat, and `Esc`, `K`, a count-in and Continue all behave (#110).

## Smaller things

- **The build is in the title bar.** A release shows its version, for example `0.10.7`. Any other build shows the last release and the commit it was made from, for example `0.10.6+3ac9c7e`. The start-up window and the text report of a take say the same, so a report always tells you which build made it.
- **The screen stays awake** while Roll Model is open, on Windows, with a switch in Settings → General (#115). Checked: it works, and it is on by default.
- **A text report of a take** (Results tab: *Save report…* and *Copy report*), for comparing takes from two builds or two settings.
- The rolling notes under the beat lights on the Metronome tab are gone: they added nothing to a click track.

## What is next

Running the recording-passes check on the V31 comes first. Next on the roadmap are accent patterns and a tap tempo for the free metronome, and a buzz roll you can record.
