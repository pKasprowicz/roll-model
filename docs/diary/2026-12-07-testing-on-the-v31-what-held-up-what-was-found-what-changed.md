---
title: Testing on the V31: what held up, what was found, what changed
date: 2026-12-07
summary: A round of tests on a real V31: what held up, the two mistakes it found (a note called a wood block, a count-in that was not silent for the device) and what changed.
issues: 88, 107, 108, 110
---
Since 0.10.5 a lot of the work has been on a drum kit instead of in code: a round of tests with the V31 and the computer's sound output, to see what the program does when it is not running on a test double. This is what was checked, what it found, and what changed.

## What was tried, and held up

- **The kit.** Listening to every instrument and to the cymbals: no complaints, so the sounds stay as they are.
- **Start-up.** Starting the program with the V31 and a controller plugged in takes no longer than starting it with nothing plugged in. I had planned to move the MIDI work off the window's thread; there is nothing to gain, so that task is closed (#34, #94).
- **MIDI in.** The pads, the hi-hat pedal, a port name given in part, a missing port and the controller's lights all behave (#108).
- **Calibration and takes.** The click for calibration and for recording now comes from the same scheduler that plays Listen, and not from a second, older one (#88). I compared three takes of the same score on 0.10.5 and on the new build. Accuracy was 87 % on average before and 91 % now, the average offset was 28 ms late before and 18 ms now, and no note was missed. The 10 ms difference is smaller than the variation between your own takes, so it is not a real shift; the clicks were even, `K` and `Esc` work during a take, and the click as a MIDI note sits right on the computer's click.

## What it found, and what changed

- **Note 76 is not a wood block on the V31.** The manual and the Settings hint said so. They now say that what a click note sounds like depends on the kit, and that 76 is only where to start.
- **MIDI clock and the count-in.** With the clock set to start *at the first beat of the music*, the V31's own metronome was heard during the count-in: I was sending the clock's ticks before the Start, and the V31 follows the ticks alone. In that mode nothing is sent now until the first beat. With *with the count-in* it works as before.
- **Recording now sends the clock too** (#110), like Listen and the Metronome tab. The `K` key only silences the computer's click: the clock, and the V31's metronome that follows it, go on. That is on purpose; if you want a way to silence both, say so.

## A new tool for comparing takes

The Results tab has a **Save report…** button and a **Copy report** button. They write the take as plain text: the settings it was made with, the figures, the offsets by third of the take, by instrument and by measure, and every note. It is how I compared the builds, and it shows what the Results page cannot: in my three takes the later bars came 20 to 30 ms later than the first one. That looks like me slowing down against the click and not like the click drifting, but I have not ruled the click out yet.

None of this is in a release yet. It goes out with the next version, after a last check of the count-in fix on the V31.
