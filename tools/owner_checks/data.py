"""The content of the owner checks: general preparation, the session form and checks A4 to F1
(the controller checks C1 to C5 are in data_controllers.py).

Source of docs/owner-checks.html. Made from the former docs/owner-checks.md (2026-11-05, updated
2026-12-11). Only checks that are still open are here; what is done is listed in DONE.
"""
from model import attach, check, choice, col, num, page, row, step, table, txt
from data_controllers import CONTROLLER_CHECKS

UPDATED = "2026-12-11"

SESSION_FIELDS = [
    txt("date", "Date of the session"),
    txt("develop_commit", "Develop build: commit (git rev-parse --short HEAD) and the day you built it"),
    txt("released", "Released build you used, if any (for example 0.10.5)"),
    txt("computer", "Computer and Windows version"),
    txt("audio", "Sound output (name) and how it is connected (wired, Bluetooth, USB interface)"),
    txt("devices", "Devices connected: V31 firmware, controller models and modes, others", long=True),
]

PREPARATION = [
    {
        "title": "The two builds",
        "body": """
<p>Some checks need the <b>released 0.10.5</b>, some the <b>current develop build</b>, some compare
the two. Both print <code>Version 0.10.5</code> on the splash until the next release, so keep them apart
by <b>folder</b>, not by the version text.</p>""",
        "items": [
            "Make a folder <code>C:\\RollModelChecks</code> with two sub-folders, <code>released</code> and <code>develop</code>.",
            "<b>Released:</b> on <a href='https://github.com/pKasprowicz/roll-model/releases'>the releases page</a> download "
            "<code>roll-model-v0.10.5-windows-x86_64.zip</code> and unzip it into <code>C:\\RollModelChecks\\released</code>.",
            "<b>Develop:</b> in the repository folder (PowerShell) build a <b>release</b> build (a debug build is slower and "
            "makes every timing check meaningless):"
            "<pre>git checkout develop\ngit pull\ncargo build --release\n"
            "Copy-Item target\\release\\roll-model.exe C:\\RollModelChecks\\develop\\\n"
            "Copy-Item examples C:\\RollModelChecks\\develop\\ -Recurse -Force</pre>",
            "Run <b>one copy at a time</b>: on Windows a MIDI port can be opened by one program only, so a second copy "
            "says \"could not open\". Both builds read the same settings; the older one ignores what it does not know.",
        ],
    },
    {
        "title": "Back up, close other programs",
        "body": "",
        "items": [
            "<b>Back up the settings</b> (close the program first to restore):"
            "<pre>Copy-Item $env:APPDATA\\RollModel C:\\RollModelChecks\\settings-backup -Recurse</pre>"
            "To go back after a session:"
            "<pre>Remove-Item $env:APPDATA\\RollModel -Recurse -Force\n"
            "Copy-Item C:\\RollModelChecks\\settings-backup $env:APPDATA\\RollModel -Recurse</pre>",
            "<b>Close</b> every other program that uses MIDI or the sound output exclusively: a DAW, a MIDI monitor, the "
            "controller's vendor software, a browser tab with WebMIDI.",
            "<b>Do not \"fix\" settings to make a check pass.</b> If something does not work, write down what you saw first, "
            "then change things.",
        ],
    },
    {
        "title": "Where things are in the program",
        "body": """
<ul>
<li><b>Tabs</b> (top row): <i>Home, Score, Rudiments, Metronome, Results, Settings</i>. Settings has pages along its top:
<i>MIDI input, Controller, Timing, Sound, General</i>.</li>
<li><b>Keys:</b> <code>R</code> record, <code>L</code> listen (again to stop), <code>M</code> metronome, <code>K</code> click
on/off, <code>Esc</code> stop everything.</li>
<li><b>Opening a score:</b> <i>Home → 📂 Open score…</i>, or drop a file on the window. The sample is
<code>examples\\basic_rock_beat.musicxml</code>.</li>
<li><b>Score and Rudiments tabs</b> (0.11.0-rc.4 and later): the top row has ⏺ Record, ⏵ Listen and the title, and at the
right end <i>zoom</i>, <i>follow</i>, <b>Layout</b>. Under it, groups of settings: <i>Measures</i> (Score only), <i>Tempo</i>
(<i>tempo</i>, <i>ramp +</i>, <i>every</i>), <i>Passes</i> (<b>passes</b>, <i>count-in</i>, <i>in Listen</i>, <i>tap'n'go</i>) and
<i>Sound</i> (<i>click (K)</i>, <i>volume</i>, <i>notes</i>). On Rudiments <i>Rudiment</i> (<i>repeats</i>/<i>time</i>, <i>start with</i>) stands in place of
<i>Measures</i>; in 0.11.0-rc.4 <i>repeats</i> and <i>lead</i> stand on the top row.
In 0.11.0-rc.3 and older the same controls stand in rows.</li>
<li><b>The MIDI input monitor:</b> <i>Settings → MIDI input → Monitor (latest first)</i>: one line per hit,
<code>ch 10 | note 38 (D2) | vel 96 | pedal 64 | Snare</code>. The controller monitor is on <i>Settings → Controller</i>.</li>
<li><b>Version:</b> the splash at start-up.</li>
</ul>""",
        "items": [],
    },
    {
        "title": "When something goes wrong",
        "body": """
<ul>
<li><code>%APPDATA%\\RollModel\\roll-model.log</code>: problems the sound and MIDI threads reported. <b>Attach it to a failed check</b>
(each check's last page has an attachment field).</li>
<li><code>%APPDATA%\\RollModel\\config.txt</code>: the settings, readable text.</li>
<li>A <b>screenshot</b> (Win + Shift + S): in this page click an attachment box and press <b>Ctrl + V</b> to paste it.</li>
<li>A <b>fail is as useful as a pass.</b> Write numbers (milliseconds, BPM, note numbers) rather than "a bit late".</li>
</ul>""",
        "items": [],
    },
]

DONE = [
    ("A1", "Passes instead of loop (#111, #113)", "2026-12-11, as expected"),
    ("A2", "The Metronome tab without the rolling notes", "2026-12-11, as expected"),
    ("A3", "The screen stays awake (#115)", "2026-12-11, as expected; closed"),
    ("B0", "Calibration through the new scheduler (#88)", "2026-11-06, positive"),
    ("B0b 1-7", "Takes through the new scheduler (#88)", "2026-12-07: no shift of the click; RV-30 verified, closed"),
    ("B0b 8", "MIDI clock Start at the first beat: silent count-in (#110)", "2026-12-14 on 0.10.6, all steps pass"),
    ("B1", "MIDI input and ports on the V31 (#108)", "2026-11-06, positive (note 76 is not a wood block: corrected)"),
    ("B2", "Start-up timing (#16)", "2026-11-06, negligible; CD-13 closed as not needed"),
    ("B4", "The kit by ear (#27)", "2026-11-06, positive"),
    ("HW-13", "MIDI clock in Listen and Metronome", "2026-11-04, positive"),
    ("FEAT-7", "MIDI clock in recording (#110)", "2026-11-07, works"),
]

WAITING = [
    ("Closing FEAT-11, UI-6, UI-7 (#116, #118, #119)", "check A8: settings per tab, the bigger menu, the right-click menu (built, not yet released)"),
    ("Closing FEAT-12 (#117)", "check A9: the history of takes (built, not yet released)"),
    ("Closing RUD-2 (#18)", "check B6: a buzz roll on the V31 (built, not yet released)"),
    ("Closing FEAT-2 (#32)", "check A7: accent patterns and tap tempo (built, not yet released)"),
    ("Closing FEAT-8 / FEAT-10 (#111, #113)", "check A5: recording N passes (released in 0.10.7)"),
    ("RV-62: allocation in the audio callback", "a hardware session"),
    ("CTL-5, CTL-6, CTL-7, RUD-4", "not checks: they need devices you may not have"),
]

CHECKS = []

CHECKS.append(check(
    "A5", "A. The current build", "Recording N passes (#111, #113)", ["#111", "#113"], "the 0.10.7 release; the V31 helps but is not needed",
    "15 min", "closing FEAT-8 and FEAT-10",
    "<p><b>What changed.</b> The <i>passes</i> box now also counts the takes of a recording: with 3 passes, <b>Record</b> makes three takes one "
    "after the other, each with its own count-in, and the status line sums them up at the end. <i>unlimited</i> records until you stop. "
    "Without the V31 you can let the takes run with no hits (they grade as all missed), which is enough for the counting.</p>",
    ["Roll Model 0.10.7 or later (the title bar says which); the sample score open on the Score tab; <i>count-in bars</i> = 1; <i>click (K)</i> ticked."],
    [page("Steps", [
        step("three", "Set <b>passes</b> to <b>3</b>, press <b>⏺ Record (R)</b> and play along (or just wait) through the three takes.",
             "The status line says <i>pass 1 of 3</i>, then <i>pass 2 of 3</i>, <i>pass 3 of 3</i>; each pass has its count-in and click; "
             "after the third the recording stops by itself and the status says <i>3 passes recorded · overall …, …, … (mean …)</i>.",
             [txt("sumline", "The summary line, as shown")]),
        step("results", "Open <b>Results</b>.", "Three takes, numbered one after the other, each with its own figures."),
        step("stop", "Passes 4: start, and press <b>Esc</b> (or R) during the third pass.",
             "It stops at once; the status says <i>Stopped after 2 of 4 passes · overall …</i>; nothing sounds afterwards."),
        step("lock", "During a recording try to change the passes box.", "It is locked while the recording runs."),
        step("endless", "Set <b>unlimited</b>, Record, let two passes go, press Esc.", "It went on until you stopped it; the summary says how many."),
        step("one", "Set passes to 1 and record.", "One take as before: the status line shows <i>Take 1: …</i>, no pass text."),
        step("feel", "Is the gap between the passes (the next count-in) right for practice, or should the passes run on without one?", None,
             [txt("gap", "Your view", long=True)], status=False),
    ])],
))

CHECKS.append(check(
    "B6", "B. The V31 and your ears", "Recording the buzz roll (#18)", ["#18"], "the V31 and a develop build",
    "20 min", "closing RUD-2, and the roll's 120 ms limit",
    "<p><b>What changed.</b> The multiple bounce (buzz) roll, rudiment 4, can be recorded. A take grades the first hit like any note, counts the "
    "bounces that follow until the note ends as the roll, and says when the roll <i>broke up</i> (more than <b>120 ms</b> without a hit). "
    "Nobody has seen what the V31 sends for a buzz, so this is the first look, and the 120 ms is a guess to check.</p>",
    ["A build made after this feature; the Rudiments tab with <b>Multiple bounce roll</b> selected, a slow tempo (60 BPM), <i>Settings → MIDI input</i> monitor visible in a second window if you can."],
    [page("Steps", [
        step("monitor", "On the Settings → MIDI input monitor, play one long buzz roll on the snare, then stop.",
             "Hits appear one after another while the roll lasts. Note how many and how far apart they are.",
             [num("bounce_count", "Hits shown for a 2 second roll", "hits"), num("bounce_gap", "The longest gap between two of them", "ms"),
              attach("monitor_shot", "Screenshot of the monitor during the roll")]),
        step("good", "Record a take of 2 repetitions (<b>R</b>) and play a good, closed buzz for the full length of each note.",
             "No <i>Extra</i> hits for the bounces; the notes grade by their first hit; no <i>Buzz roll … broke up</i> line in the feedback.",
             [txt("good_result", "The Results page: grades, extra, feedback", long=True), attach("good_shot", "Screenshot of Results")]),
        step("broken", "Record again and stop buzzing halfway through each note.",
             "The feedback says the buzz roll broke up and gives the longest silence; the grade is OK at best.",
             [txt("broken_result", "The feedback line", long=True)]),
        step("limit", "Is 120 ms about right? Play a buzz that you would call open (a few separate bounces) and one that is still closed.",
             "The open one is reported as broken and the closed one is not.",
             [txt("limit_view", "Which gap felt like the boundary, in ms", long=True)], status=False),
        step("double", "Play a closed roll that is a bit loose: do double triggers or the pad's own ringing add hits that you did not play?",
             "Not necessary: note what the take reports as extra hits outside the roll.", [txt("double_note", "What you saw", long=True)], status=False),
    ])],
))

CHECKS.append(check(
    "A7", "A. The current build", "Accent patterns and tap tempo on the Metronome tab (#32)", ["#32"], "the candidate 0.11.0-rc.4; headphones or speakers",
    "10 min", "closing FEAT-2",
    "<p><b>What changed.</b> On the Metronome tab each beat circle can be clicked to make that beat an <i>accent</i> (thick red ring), a "
    "<i>normal</i> beat or <i>silent</i> (a small dot). A <b>Tap tempo (T)</b> button and the <b>T</b> key set the tempo from your taps.</p>",
    ["A build made after this feature (the title bar shows the commit); the Metronome tab open; click on, subdivision <i>none</i>, 4 beats, about 100 BPM."],
    [page("Steps", [
        step("cycle", "Click the second circle once, twice, three times.", "It becomes an accent (thick red ring), then normal, then silent (a dot); the first click on the first circle makes it normal.",
             [attach("cycle_shot", "Screenshot of the circles in three states")]),
        step("hear", "Press <b>Start (M)</b> with the pattern accent, normal, silent, normal.",
             "You hear a high click, a normal one, a gap (the bar keeps its length), a normal one. The lights still run through all four beats.",
             [txt("hear_note", "What you heard", long=True)]),
        step("sub", "Set the subdivision to <b>eighths</b> while it runs.", "After a moment it restarts; the silent beat has no main click, but its half beat still sounds."),
        step("last", "Make every beat silent, one at a time.", "The last sounding beat skips <i>silent</i>: the bar cannot become all silent."),
        step("beats", "Change <b>beats per bar</b> to 6, then back to 4.", "The beats you set keep their levels; new beats are normal."),
        step("keep", "Close the program and open it again.", "The pattern is as you left it."),
        step("tap", "Click <b>Tap tempo (T)</b> four times in a steady rhythm, and again with the <b>T</b> key.",
             "From the second tap the tempo (and the status line) follows your taps; a pause of more than two seconds starts again.",
             [num("tap_bpm", "The tempo after tapping 4 times at about 80 BPM", "BPM")]),
        step("feel", "Is clicking a circle a good way to set an accent, and is the accent loud enough to tell from a normal beat?", None,
             [txt("accent_view", "Your view", long=True)], status=False),
    ])],
))

CHECKS.append(check(
    "A6", "A. The current build", "The build name in the title bar", ["–"], "the release archive and a build from a branch",
    "10 min", "knowing which build a report came from",
    "<p><b>What changed.</b> The title bar, the start-up window and the text report of a take name the build: a release shows its version "
    "(<code>0.10.7</code>); any other build shows the last release and the commit (<code>0.10.7+abc1234</code>, with <code>-dirty</code> "
    "when files git tracks were changed). The build from a tag has only been checked by reading the code, never opened.</p>",
    ["The 0.10.7 archive from the GitHub release page, unpacked; for step 3, a build you made yourself with <code>cargo run</code>."],
    [page("Steps", [
        step("release", "Start the program from the release archive and read the <b>title bar</b>.",
             "<code>Roll Model 0.10.7</code>, with no commit after the version.", [txt("release_title", "The title bar, as shown")]),
        step("splash", "Look at the start-up window while it loads.", "It says <i>Version 0.10.7</i>."),
        step("own", "Start a build from your own checkout (<code>cargo run --release</code>).",
             "The title bar shows the version with <code>+</code> and a short commit (and <code>-dirty</code> if you have uncommitted changes).",
             [txt("own_title", "The title bar, as shown")]),
        step("report", "Make a take, open <b>Results</b> and use <b>Copy report</b>.", "The report has a <i>Version</i> line with the same text as the title bar."),
    ])],
))

CHECKS.append(check(
    "A4", "A. The current build", "The diary site", ["–"], "a browser", "10 min", "telling people about it",
    "<p>The public development diary is built from <code>develop</code>. This is a read-through by a person: "
    "<a href='https://pkasprowicz.github.io/roll-model/diary/'>pkasprowicz.github.io/roll-model/diary/</a>. "
    "The start page links to it since 0.10.7.</p>",
    ["Open the diary address in a browser (no build, no program)."],
    [page("Look", [
        step("list", "The list shows <b>six entries</b>, the newest first; open each, follow the links in them (issues, the manual, the roadmap).",
             "Every entry opens; no link is dead.", [txt("dead", "Dead or wrong links (address and where)", long=True)]),
        step("roadmap", "Open <code>/diary/roadmap/</code>: three lists, <b>Now</b>, <b>Next</b>, <b>Later</b>.",
             "They hold what you expect. (A label change on GitHub — <code>roadmap:now</code>, <code>roadmap:next</code>, "
             "<code>roadmap:later</code> — shows within a day.)",
             [txt("roadmap_note", "What is missing or in the wrong list", long=True)]),
        step("feed", "Open <code>/diary/feed.xml</code> in a feed reader or the browser.", "Six entries with summaries."),
        step("phone", "Open the diary on a phone, or in a narrow browser window.", "The text is readable; nothing scrolls sideways.",
             [attach("shot", "Screenshot if something is off")]),
        step("read", "Read it as a drummer who has never seen the project.",
             "No sentence is unclear; no claim goes further than what is true.",
             [txt("wording", "Wording to change (quote the sentence)", long=True)]),
    ])],
))

CHECKS.append(check(
    "B3", "B. The V31 and your ears", "Rudiments on the V31: double triggers, flams and drags (#15, HW-10)",
    ["#15"], "the V31, headphones, a quiet room", "45 min", "rudiment tuning, RUD-1 (E1)",
    "<p>Two things can only be judged by hand and by ear: fast rudiments on a mesh pad (<b>double triggers</b>) and the grace "
    "notes of flams and drags (<b>spacing and loudness</b>). <i>Extra</i> hits in Results are the double triggers.</p>",
    ["The develop or the released build, a <b>release</b> build. V31 on USB; <i>Settings → MIDI input</i>: hit a pad, "
     "the monitor shows the hit and the instrument.",
     "Headphones on, a quiet room."],
    [
        page("A. Double triggers", [
            step("proc", "<i>Rudiments</i> tab, rudiment <b>#1 Single stroke roll</b>, 60 BPM. <b>Record</b> a take, play cleanly for 8 bars, "
                 "open <i>Results</i>. Raise the tempo to 120, 160, 200 and repeat. Same for <b>#16 Single paradiddle</b> and "
                 "<b>#33 Double drag tap</b>.",
                 "<b>Extra</b> is 0 at tempos that are not too fast for you.",
                 [table("first_extra", "The first tempo at which extra hits appear", [col("bpm", "first tempo with extras", "number", "BPM"),
                                                                                       col("none", "none up to 200", "ok")],
                        [row("r1", "#1 Single stroke roll"), row("r16", "#16 Single paradiddle"), row("r33", "#33 Double drag tap")])],
                 status=False),
            step("retrigger", "If extras appear at tempos you do not think are too fast: raise the pad's <b>retrigger</b> or sensitivity "
                 "on the V31 (a V31 setting, not the program's) by one step and repeat.",
                 "Extras go away, or you learn the setting is not the cause.",
                 [txt("setting", "V31 setting you changed (name, from → to)"), txt("effect", "Effect", long=True)], status=False),
            step("shot", "Screenshot of the Results page of the worst take.", None, [attach("shot", "Results page")], status=False),
        ]),
        page("B. By ear (Listen: the button or L)", [
            step("single", "#1 single stroke roll: listen.", "Even spacing, no accents."),
            step("flams", "#20 to #24 (flam, flam accent, flam tap, flamacue, flam paradiddle): the grace note should come about 35 ms "
                 "before the main note, audible but quieter.", "It sounds like a flam.",
                 [choice("flam", "The grace note is", ["too early (two notes)", "right", "too late (one thick note)"])]),
            step("drags", "Drags #31 to #33, #36, #37: two grace notes before the main note.", "It sounds like a drag.",
                 [choice("drag", "The grace notes are", ["too early", "right", "too late"])]),
            step("rolls", "Rolls #7 to #15: listen to the roll's ending and compare with the PAS chart (see check E1).",
                 "Each ends as written.", [txt("wrong", "Rolls that end wrongly (numbers)", long=True)]),
        ]),
        page("C. The controller on the rudiments (HW-9)", [
            step("ctl", "Only if you have the controller: with the V31 sending hits as well, turn the encoders on the Rudiments tab "
                 "(tempo, repeats, lead, rudiment).", "The mapping stays correct while the V31 sends hits.",
                 [txt("ctl_note", "What went wrong", long=True)]),
        ]),
    ],
))

CHECKS.append(check(
    "B5", "B. The V31 and your ears", "WAV override and the hi-hat choke (#30, SND-3)", ["#30"],
    "headphones, one short drum WAV (mono or stereo, 16 or 24 bit), a text file renamed to Snare.wav", "15 min",
    "closing SND-3",
    "<p>A WAV file in the sounds folder replaces the built-in sound of that instrument; a damaged file must be reported and the "
    "built-in sound used. An open hi-hat must be cut off cleanly when the hat closes.</p>", [
        "<i>Settings → Sound</i> shows the path of the <b>sounds folder</b> (next to the settings file); open it.",
        "Put your WAV there named exactly <code>Kick.wav</code>. Put the fake <code>Snare.wav</code> (junk text) there too.",
        "Restart the program."],
    [page("Steps", [
        step("kick", "<i>Settings → Sound</i> → ⏵ on <b>Kick</b>.", "You hear <b>your sample</b>, at a level like the built-in sounds.",
             [choice("kick_level", "Your sample sounds", ["right and levelled", "too quiet", "too loud", "wrong"])]),
        step("snare", "⏵ on <b>Snare</b>.", "The <b>built-in</b> snare sounds, and the program reports that the file could not be read "
             "(status line or <code>roll-model.log</code>).",
             [choice("snare_report", "The damaged file was", ["reported and the built-in sound played", "not reported", "silence"]),
              attach("log", "roll-model.log if not reported")]),
        step("choke", "Listen to a score with an <b>open hi-hat followed by a closed one</b> (or hit the open hat on the V31 and press the pedal).",
             "The open hat is <b>cut off</b> at the moment the hat closes, cleanly (no click or burst).",
             [choice("choke_clean", "The cut is", ["clean", "clicks", "a burst", "no cut"])]),
        step("cleanup", "Remove both files from the sounds folder.", "The built-in sounds are back after a restart."),
    ])],
))

CHECKS.extend(CONTROLLER_CHECKS)

CHECKS.append(check(
    "D1", "D. A real mouse", "Mouse and wheel (#29, UI-1)", ["#29"], "a real mouse with a wheel (a touchpad is not the same)", "15 min",
    "closing UI-1", "<p>Only the keyboard and headless tests have exercised these.</p>",
    ["A mouse with a wheel, the develop build, the sample score open."],
    [page("Steps", [
        step("layout", "<i>Score</i> tab → <b>Layout</b>. Change <i>bars per row</i> (drag, and the wheel over it), <i>start a row at bar</i>, "
             "<i>new row after a pause</i>. Click outside: the popup closes. Open it again.", "Your values are kept."),
        step("mixer", "<i>Settings → Sound → Instruments</i>. While <b>Listen</b> plays: <b>Mute</b> the kick, un-mute; <b>Solo</b> the snare, "
             "un-solo; <b>⏵</b> on several instruments.", "Each button works with one click; each ⏵ sounds on its own."),
        step("wheel", "Hover a slider and scroll one notch: tempo, volume, count-in, ramp, zoom, the <b>passes</b> box.",
             "It changes by <b>one step</b> and <b>the page does not scroll</b> at the same time."),
        step("click", "Click around: tabs, the Home tab's recent scores and the × to remove one, the Settings page tabs.",
             "Each responds to <b>one click</b>.",
             [txt("trouble", "Anything that needs two clicks, jumps, scrolls under the wheel, or is too small to hit", long=True)]),
    ])],
))

_FLAGGED = [("r7", "#7"), ("r8", "#8"), ("r9", "#9"), ("r10", "#10"), ("r11", "#11"), ("r12", "#12"), ("r13", "#13"), ("r14", "#14"),
            ("r15", "#15"), ("r30", "#30 Flam drag"), ("r36", "#36 Drag paradiddle #1"), ("r37", "#37 Drag paradiddle #2")]

CHECKS.append(check(
    "E1", "E. Reading and decisions", "The flagged rudiment rows (#14, RUD-1)", ["#14"], "the PAS chart (PDF)", "30 min",
    "docs/rudiments.md and the manual's table",
    "<p><code>docs/rudiments.md</code> lists the 40 PAS rudiments. The rows marked ⚑ were read from a small engraving and the "
    "<b>note values</b> may be wrong (the sticking was read carefully and is tested).</p>",
    ["Open the <a href='https://www.coloradomesa.edu/marching-band/documents/rudiments.pdf'>PAS chart</a> (PAS, 1984).",
     "Open <code>docs/rudiments.md</code> next to it (in the repository or on GitHub)."],
    [page("Compare the flagged rows", [
        step("rows", "For each flagged row find the rudiment in the chart and compare <b>only the note values</b> (eighth, sixteenth, "
             "the closing note of a roll). Tick <i>right</i>, or write the correct values in the chart's own words "
             "(\"eighth, then four sixteenths\").", None,
             [table("rows", "Rudiment rows", [col("ok", "the catalogue is right", "ok"), col("correct", "the correct values", "text")],
                    [row(r, name) for r, name in _FLAGGED])], status=False),
    ])],
))

CHECKS.append(check(
    "E2", "E. Reading and decisions", "The bar numbering (#31, UI-2)", ["#31"], "a decision", "5 min", "UI-2",
    "<p>Bars drawn in the score show their <b>printed number</b> (repeated after unrolling repeats). The Measures sliders and "
    "<i>start a row at bar</i> count by <b>position</b>. Open a score with repeats to see it: after a repeat the picture and the "
    "slider values differ.</p>", [],
    [page("Decide", [step("decision", "Which should it be?", None, [
        choice("pick", "Decision", ["(a) show both numbers on the bars", "(b) make the sliders use the printed numbers",
                                   "(c) leave it and explain it in the manual"]),
        txt("why", "Why (optional)")], status=False)])],
))

CHECKS.append(check(
    "E3", "E. Reading and decisions", "The name (#36, NAME-1)", ["#36"], "web searches", "30 min", "the wide release",
    "<p>THE ROLL MODEL is a registered US trademark (Tune Up Fitness Worldwide, Inc.; Jill Miller's book and method), a different "
    "field; class 41 (education) may overlap. Nothing was checked in the EU or elsewhere. This is not legal advice; if the overlap "
    "matters to you, ask a trademark lawyer.</p>", [],
    [page("Search", [
        step("us", "<a href='https://tmsearch.uspto.gov/'>USPTO</a>: search \"roll model\"; look at live entries in classes <b>9</b> (software), "
             "<b>28</b> and <b>41</b>.", None, [txt("us_f", "Owner, goods, status", long=True)], status=False),
        step("eu", "<a href='https://www.tmdn.org/tmview/'>TMview</a>: \"roll model\" and \"rollmodel\". UK: "
             "<a href='https://www.gov.uk/search-for-trademark'>gov.uk trademark search</a>.", None,
             [txt("eu_f", "Findings", long=True)], status=False),
        step("web", "The web, GitHub and app stores: \"Roll Model\" with <i>drum, rudiments, metronome, practice app</i>.", None,
             [txt("web_f", "Any product in music or education (links)", long=True)], status=False),
        step("dom", "Domains and handles you would want (<code>rollmodel.app</code> and the like).", None,
             [txt("dom_f", "Free / taken", long=True)], status=False),
    ]), page("Decide", [step("decision", "A rename touches the repository, the crates, the manual, the developer guide and the diary: "
                             "it becomes its own task.", None,
                             [choice("pick", "Decision", ["keep the name", "rename"]), txt("new", "New name, if any")], status=False)])],
))

CHECKS.append(check(
    "E4", "E. Reading and decisions", "The local folder (#37, NAME-2)", ["#37"], "a decision", "1 min", "NAME-2",
    "<p>Rename <code>D:\\projects\\DrumTutor</code> to match the program? Best done between sessions, with no editor or AI session "
    "open in the folder; old transcripts will no longer find their paths.</p>", [],
    [page("Decide", [step("decision", "Rename the folder?", None, [choice("pick", "Decision", ["yes", "no", "later"])], status=False)])],
))

_PROGRAMS = [("mscore", "MuseScore 4", "File → Export → <i>MusicXML</i> (choose the drum part only)"),
             ("gp", "Guitar Pro 8", "File → Export → <i>MusicXML</i>"),
             ("sib", "Sibelius", "File → Export → <i>MusicXML</i>"),
             ("dorico", "Dorico", "File → Export → <i>MusicXML</i>")]

CHECKS.append(check(
    "E5", "E. Reading and decisions", "Your own exports (#56, IMP-5)", ["#56"], "MuseScore, Guitar Pro, Sibelius, Dorico (as many as you have)",
    "30 min", "the manual's list of programs; IMP-7",
    "<p>If the export route fails for your files, IMP-7 (a direct reader) wakes up; otherwise it stays parked. "
    "<b>Do not commit scores that are copyrighted songs.</b></p>", [],
    [page(name, [step(pid, f"Export a drum part as MusicXML ({how}). In Roll Model: <i>Home → 📂 Open score…</i>. Check bar by bar against the "
                      "original: every <b>instrument on the right line</b>, <b>repeats and endings</b>, the <b>tempo</b> and the "
                      "<b>time signature</b>, <b>grace notes</b>, nothing <b>missing or doubled</b>.",
                      "It opens and looks like the original. Mark <i>skipped</i> if you do not have the program.",
                      [txt(pid + "_err", "Error message, or what is wrong (bar number and what)", long=True),
                       attach(pid + "_shot", "Screenshot of the problem")])])
     for pid, name, how in _PROGRAMS],
))

CHECKS.append(check(
    "F1", "F. Other machines", "Linux and macOS (#51, AUD-14)", ["#51"], "those machines", "1 h each", "AUD-14",
    "<p>Does it build, play and what latency does the system give? Do each machine you have; mark the other <i>skipped</i>. "
    "The screen keep-awake is Windows-only until these machines are tried.</p>", [],
    [page(name, [
        step(mid + "_build", "<b>Build.</b> " + build, "It builds.", [txt(mid + "_os", "Distribution / version, machine")]),
        step(mid + "_run", "<b>Run</b> <code>target/release/roll-model</code>: the splash shows. Open the sample score; press <b>Listen</b>, then "
             "<b>M</b> (metronome). <i>Settings → Sound</i> shows the open output and its rate.",
             "You hear the music and the click.", [txt(mid + "_out", "Output name and rate")]),
        step(mid + "_lat", "<b>Latency</b> (needs an output wired back to an input): "
             "<pre>cargo run --release --example audio_latency -- list\n"
             "cargo run --release --example audio_latency -- run \"&lt;part of the output name&gt;\" \"&lt;part of the input name&gt;\" 40</pre>"
             "Turn the loopback level so the clicks are clear but the printed peak does not clip.",
             "A latency number.", [num(mid + "_ms", "Latency", "ms")]),
        step(mid + "_buf", "<b>A fixed buffer size.</b> The engine accepts any block size; is the system's buffer smaller than Windows' 22 ms floor? "
             "Do not change code, just report.", None,
             [txt(mid + "_host", "Audio host (ALSA / PipeWire / CoreAudio) and whether <code>BufferSize::Fixed</code> is honoured", long=True)],
             status=False),
    ]) for mid, name, build in [("linux", "Linux", "<code>sudo apt install libasound2-dev pkg-config</code> (or your system's equivalent), then "
                                 "<code>cargo build --release</code>."),
                                ("mac", "macOS", "<code>cargo build --release</code>.")]],
))

CHECKS.sort(key=lambda c: c["id"])

CHECKS.append(check(
    "A8", "A. The current build", "Settings per tab, the bigger menu, the right-click menu", ["#116", "#118", "#119"], "the candidate 0.11.0-rc.4; headphones or speakers",
    "10 min", "closing FEAT-11, UI-6 and UI-7",
    "<p><b>What changed.</b> Score, Rudiments and Metronome each keep their own click volume, count-in and so on; the buttons at the top are "
    "bigger; a right click on a measure offers where to start and stop.</p>",
    ["A build made after these features; the sample score open."],
    [page("Steps", [
        step("apart", "On <b>Score</b> set count-in 2, click volume low, passes 3. Open <b>Rudiments</b> and <b>Metronome</b>.",
             "Neither took over those values; change theirs, go back, and Score is as you left it."),
        step("keep", "Close the program and open it again.", "Each tab has its values back (unlimited passes start as 1)."),
        step("menu", "Hit the menu buttons with the mouse from where you sit, and make the window narrow.",
             "They are easy to hit; in a narrow window they wrap to a second row.", [txt("menu_view", "Your view", long=True)]),
        step("context", "Right-click measure 2: <i>Start here</i>; measure 3: <i>Stop here</i>; then <i>The whole score</i>.",
             "The highlight and the from/to sliders follow; the menu closes after a choice."),
        step("locked", "Right-click while a take records.", "The menu says it is locked."),
    ])],
))

CHECKS.append(check(
    "A9", "A. The current build", "History of takes on the Results tab", ["#117"], "the candidate 0.11.0-rc.4; the V31 helps",
    "10 min", "closing FEAT-12",
    "<p><b>What changed.</b> Results lists the takes of the session at the side, by exercise, the passes of one recording framed together and counted from 0; a "
    "click shows the report, a chart along the time of the take and the recorded measures as you played them. Takes and recordings can be deleted. "
    "Ticked takes are exported as one HTML page: a list at its side, one take at a time, in two tabs.</p>",
    ["The candidate 0.11.0-rc.4; record one take, then 3 passes of two measures, then a take on a rudiment."],
    [page("Steps", [
        step("list", "Open <b>Results</b>.", "The list is at the side, by exercise; the 3 passes are framed together with their mean.", [attach("list_shot", "Screenshot of the list")]),
        step("pick", "Click an older take.", "The figures, the chart and the score are those of that take (only the recorded measures), also after you changed tab or score."),
        step("delete", "Fold and unfold a recording; delete one of its takes, then a whole recording (🗑, then <i>Delete?</i>).",
             "Folding hides its takes; after a delete the takes left are numbered from 0; the deleted ones are gone from every tab."),
        step("chart", "Hover marks in the chart.", "Instrument, grade and offset; early is above the line, late below.", [attach("chart_shot", "Screenshot of the chart")]),
        step("export", "Tick the framed passes and one other take, press <b>Export</b>, open the file in a browser.",
             "One page: clicking a take in its list shows only that take; <i>Recording</i> and <i>Performance</i> switch its two views; the groups in the list fold, and the bar chart is closed until opened.",
             [attach("export_file", "The exported page")]),
        step("want", "Should the history be kept between sessions, and is anything missing from the picture?", None,
             [txt("want_view", "Your view", long=True)], status=False),
    ])],
))

CHECKS.append(check(
    "A10", "A. The current build", "Tap'n'go between passes", ["#120"], "the candidate 0.11.0-rc.4; the V31",
    "5 min", "closing FEAT-13",
    "<p><b>What changed.</b> With <i>tap'n'go</i> on, a recording of several passes waits after each one until a pad is hit.</p>",
    ["Connect the V31; on <b>Score</b> pick two measures, set passes 3 and switch <b>tap'n'go</b> on."],
    [page("Steps", [
        step("wait", "Record and play the first pass.", "It stops after the pass; a strip above the status line asks for a tap and covers nothing of the score."),
        step("tap", "Hit one pad once.", "The next pass starts with its count-in; the tap is not graded as a note."),
        step("ring", "Let a cymbal ring, or play one stroke too many right after a pass.", "It does not start the next pass by itself."),
        step("stop", "At a wait, press <b>Stop</b> (or Esc).", "The recording ends; the status line says how many passes were recorded."),
        step("tapview", "Is the wait long or short enough before a tap counts, and is the notice where you see it?", None,
             [txt("tap_view", "Your view", long=True)], status=False),
    ])],
))

CHECKS.append(check(
    "A11", "A. The current build", "The new layout of the Score tab's controls", ["–"], "the candidate 0.11.0-rc.4; a mouse",
    "5 min", "keeping the layout",
    "<p><b>What changed.</b> The settings of the Score and Rudiments tabs stand in groups whose sliders line up; zoom, "
    "<i>follow</i> and <b>Layout</b> are at the right end of the Record row.</p>",
    ["A score open on the <b>Score</b> tab, the window maximised."],
    [page("Steps", [
        step("wide", "Look at the controls with the window maximised.", "Four groups in one row, nothing cut off, the score has most of the height."),
        step("narrow", "Make the window as narrow as it goes, then widen it again.", "The groups go two by two and back; nothing runs off the right edge."),
        step("wheel", "Turn the mouse wheel over a slider, and over its caption (<i>tempo</i>, <i>volume</i>).", "The value moves one step per notch."),
        step("view", "From the drum stool: is anything you use often hard to find or to hit?", None,
             [txt("layout_view", "Your view", long=True)], status=False),
    ])],
))

CHECKS.append(check(
    "A12", "A. The current build", "Unlimited passes, the length of a pass and a rating for each hand", ["–"], "a develop build after 0.11.0-rc.4; the V31",
    "5 min", "keeping these in the next release",
    "<p><b>What changed.</b> <i>unlimited</i> is a tick box beside <i>passes</i>; Rudiments has <i>repeats</i> or <i>time</i>, and <i>start with</i>, "
    "and each hand is rated.</p>",
    ["Connect the V31; open <b>Rudiments</b> and choose the single paradiddle."],
    [page("Steps", [
        step("endless", "Set passes to 3, tick <b>unlimited</b>, then untick it.", "The field greys out while ticked and shows 3 again after."),
        step("perpass", "Set <b>repeats</b> to 2, then 8; press Listen each time.", "One pass is 2 bars, then 8 bars."),
        step("timed", "Click <b>repeats</b> so it reads <b>time</b>, set 1:00, press Listen; then change the tempo.", "The group's title shows repetitions and time near 1:00; the count follows the tempo; Listen lasts that long after the count-in."),
        step("hand", "Choose <b>Left</b> under <b>start with</b>.", "The sticking and the letters under the notes start with the left hand."),
        step("rate", "Record a take playing one hand clearly late or softer.", "Beside the grade stand R and L ratings; the weaker hand is rated lower."),
        step("view", "Is a rating per hand by the written sticking useful to you?", None,
             [txt("hand_view", "Your view", long=True)], status=False),
    ])],
))
