"""Controller checks C1 to C5 (from docs/hardware-test-plan.md, sessions 2 to 6).

The long reference stays in that plan; here every step says what to press and the answers go
into tables: tick the row when the monitor showed what is expected, write the monitor's line when not.
"""
from model import attach, check, choice, col, num, page, row, step, table, txt

SAW = [col("ok", "as expected", "ok"), col("saw", "what the monitor showed (if different)", "text")]

MONITOR_HELP = ("A monitor line reads <code>ch 1 · note 95 on, velocity 127 → record</code>: the channel, what the device sent, what the "
                "preset does with it. <code>(not bound)</code> means the device sent it and the preset has no line for it; "
                "<code>silent</code> means nothing appeared. <b>Do not edit the preset</b>: the AI session corrects it from your answers.")

CONTROLLER_PREP = [
    "Read once: <i>docs/hardware-test-plan.md → Before you start</i> (how to put each controller in the right mode).",
    "Put the controller in its mode: the X-Touch devices in <b>MC / Mackie Control</b> mode (chosen while plugging in the USB cable), "
    "the Korg nanoKONTROL2 in <b>CC mode</b>, the Novation on a <b>factory template</b>.",
    "Start a <b>release</b> build (develop). <i>Settings → Controller</i>: choose the preset and keep the <b>Monitor (latest first)</b> in view.",
]


def _mini_rows():
    top = [("89", "Shift (hold)"), ("90", "Tempo −5"), ("40", "Tempo +5"), ("41", "Click on/off"), ("42", "Tap tempo"),
           ("43", "Notes on/off"), ("44", "Metronome on/off"), ("45", "Next tab")]
    bottom = [("MC", "87", "Loop worst bar"), ("(blank)", "88", "Discard take"), ("rewind", "91", "Range back"),
              ("fast forward", "92", "Range forward"), ("LOOP", "86", "Loop"), ("stop", "93", "Stop"), ("play", "94", "Listen"),
              ("record", "95", "Record")]
    enc = [("Tempo", "100 % tempo"), ("First bar", "–"), ("Last bar", "–"), ("Click volume", "–"), ("Music volume", "–"),
           ("Count-in", "–"), ("Bars per row", "–"), ("Recent scores", "Open score")]
    return (
        [row(f"t{i + 1}", f"top {i + 1}: {act}", f"note {n}") for i, (n, act) in enumerate(top)],
        [row(f"b{i + 1}", f"bottom {i + 1} ({lab}): {act}", f"note {n}") for i, (lab, n, act) in enumerate(bottom)],
        [row(f"e{i + 1}", f"encoder {i + 1}: {t}" + (f", push: {p}" if p != "–" else ""), f"turn cc {16 + i}, push note {32 + i}")
         for i, (t, p) in enumerate(enc)],
    )


_TOP, _BOTTOM, _ENC = _mini_rows()

C1 = check(
    "C1", "C. Controllers", "X-Touch Mini: the numbers, the layers, the picture, the Rudiments tab (#1, #2, #4, #17)",
    ["#1", "#2", "#4", "#17"], "the X-Touch Mini in MC mode", "45 min", "the default preset",
    "<p>The Mini is the default controller; its preset is the one most people will run. Does what the preset expects match what the device "
    "sends? Press or turn each control <b>once</b>, read the monitor, and compare. " + MONITOR_HELP + "</p>",
    CONTROLLER_PREP + ["Choose the preset <b>Behringer X-Touch Mini</b>. The top bar shows the controller's name with a <b>green dot</b> "
                       "(red: press <b>⟳ Refresh and reconnect</b>)."],
    [
        page("HW-1 · Buttons (layer A)", [
            step("top", "Press the <b>top row</b> of buttons, left to right.", "Each sends the note in the table and does the thing named.",
                 [table("top", "Top row", SAW, _TOP)], status=False),
            step("bottom", "Press the <b>bottom row</b>, left to right.", "As in the table.",
                 [table("bottom", "Bottom row", SAW, _BOTTOM)], status=False),
        ]),
        page("HW-1 · Encoders and fader", [
            step("enc", "Turn each encoder <b>slowly one click clockwise</b>, then one counter-clockwise, then <b>push</b> it.",
                 "As in the table.", [table("enc", "Encoders", SAW, _ENC)], status=False),
            step("kind", "Read the <b>values</b> of the single clicks: clockwise 1 / counter-clockwise 65 is <code>mackie</code> (expected); "
                 "1 and 127 is <code>twos</code>; 65 and 63 is <code>offset</code>; 65 and 1 is <code>signbit2</code>.",
                 "mackie. The wrong kind makes encoders run backwards.",
                 [choice("kind", "Encoder kind", ["mackie", "twos", "offset", "signbit2", "other"]),
                  txt("clicks", "The values you saw (clockwise / counter-clockwise)")]),
            step("fader", "Move the fader slowly from bottom to top.", "<code>ch 1 · fader N</code> with N from 0 to 16383.",
                 [num("fader_lo", "N at the bottom"), num("fader_hi", "N at the top")]),
        ]),
        page("HW-1 · Lights and rings", [
            step("lights", "Check the device obeys the program's light messages.", None, [table("lights", "Lights", SAW, [
                row("l1", "Button light: on layer A press <b>Click</b> (top 4)", "its light switches on, off again on the next press"),
                row("l2", "Layer light: press <b>Record</b> with a score loaded", "record light on during recording, off when it ends"),
                row("l3", "Ring: turn encoder 1 (tempo)", "the ring shows a position that moves with the value"),
                row("l4", "Ring range: to the highest and lowest values", "fills and empties; no flicker, no dark ring at an extreme"),
                row("l5", "Layer B: press the layer B button, then <b>mute 1</b>", "its light follows the mute state of the Kick group")])],
                 status=False),
        ]),
        page("HW-2 · Layers", [
            step("hw2", "Press <b>LAYER A</b>, then the first top-row button (expect note 89). Press <b>LAYER B</b>, then the same button. Same with "
                 "encoder 1 (one click) and the fader.", "The same numbers in A and in B; the monitor shows <code>layer switch</code> "
                 "when you press a LAYER button.",
                 [choice("same", "Numbers in A and B", ["the same", "different in B (list them)"]),
                  choice("switch", "A LAYER button shows <code>layer switch</code>", ["yes", "no", "nothing appears at all"]),
                  txt("layer_b", "Layer B numbers for every control, if they differ", long=True)]),
        ]),
        page("HW-4 · The drawn picture", [
            step("pic", "Click the controller's name in the top bar: the help screen opens with a picture of the Mini. Hold the real Mini next "
                 "to the screen with the LAYER buttons nearest you. Compare: the two rows of 8 buttons and their order; the printed symbols "
                 "on the bottom row (MC, blank, rewind, fast forward, LOOP, stop, play, record); eight encoders above the buttons and the "
                 "fader on the right; the LAYER buttons; the labels against what each control did in HW-1; press LAYER B: the labels change.",
                 "The picture looks like the device.",
                 [txt("diff", "Differences (which two labels are swapped, ...)", long=True), attach("photo", "A photo of the device next to the help screen")]),
        ]),
        page("HW-9 · The Rudiments tab", [
            step("rud", "Click the <b>Rudiments</b> tab, pick rudiment #1. Layer A: turn the encoders and press the buttons.", None,
                 [table("rud", "Controls", SAW, [
                     row("c1", "encoder 1", "tempo in BPM"), row("c2", "encoder 2", "how often the rudiment repeats"),
                     row("c3", "encoder 3", "which hand leads"), row("c8", "encoder 8", "the rudiment (moves through the list)"),
                     row("c34", "rewind / fast forward", "previous / next rudiment"), row("cp", "push of encoder 1", "back to the starting tempo"),
                     row("ct", "tempo −5 / tempo +5", "tempo −5 / +5 BPM")])], status=False),
            step("lock", "Start a recording with the record button; turn encoders 2, 3 and 8; stop with stop. Then press listen, then stop.",
                 "While it records nothing changes (the controls are locked); listen plays the rudiment.",
                 [txt("rud_wrong", "Anything wrong, backwards, or too coarse or too fine a step (\"encoder 2 skips 3 repeats per click\")", long=True)]),
        ]),
    ],
)

C2 = check(
    "C2", "C. Controllers", "The Manage window and Learn (#7, HW-7)", ["#7"], "the Mini (and a generic controller if you have one)", "30 min",
    "RV-70 (the Learn logic was rebuilt: this is also the check of that change)",
    "<p>The Learn flow was only tested with simulated messages. A real endless encoder, a real mouse and a real device may behave "
    "differently (double messages, repeated notes, another encoding). This session adds and deletes presets named \"Test…\".</p>",
    CONTROLLER_PREP + ["Back up <code>%APPDATA%\\RollModel\\controllers\\</code> if it holds presets you care about."],
    [
        page("A and B · The window, copy, rename, delete", [
            step("window", "<i>Settings → Controller → <b>Manage</b></i>. Click different presets; move, resize, close the window; close the main window.",
                 "Presets are grouped as \"Mackie Control\" and \"Generic MIDI\"; clicking one chooses it; the window moves and closes without "
                 "losing the main window's focus; closing the main window closes it."),
            step("copy", "Click <b>Behringer X-Touch Mini</b>, then <b>Copy</b>.", "A copy such as \"Behringer X-Touch Mini 2\" appears and is chosen."),
            step("rename", "Rename it to <b>Test mini</b>. Then try an existing name, and a name with a slash (<code>a/b</code>).",
                 "The file is renamed too; the bad names give a message and no change."),
            step("delete", "<b>Delete…</b> → confirm. Then try to rename or delete the built-in <b>Behringer X-Touch Mini</b>.",
                 "The copy goes and the selector falls back; the built-in one refuses."),
        ]),
        page("C · Learning a button", [
            step("learn_btn", "Copy the Mini again. Find <b>Stop</b>, click <b>Learn</b>, press a <b>different</b> button of the Mini. Press that button.",
                 "The row shows that button's note; the button now does \"stop\"."),
            step("clear", "Click <b>Clear</b> on the row; press the button.", "The binding goes; the monitor says \"not bound\"."),
            step("chain", "Tick <b>After learning a control, go on to the next action</b>; learn three actions in a row. Then <b>Cancel</b> while one waits.",
                 "It goes on by itself; Cancel stops the waiting.",
                 [choice("wrongnum", "A button <i>release</i> was learned by mistake, or one press learned twice", ["no", "yes (describe below)"]),
                  txt("learn_note", "Problems", long=True)]),
        ]),
        page("D · Learning an endless encoder", [
            step("enc", "Find <b>Tempo</b>; choose the kind that matches (mackie by default for the X-Touch); <b>Learn</b>; turn the encoder one click clockwise.",
                 "The row shows <code>cc N</code> and the kind; the tempo goes <b>up</b> clockwise (if down: the kind is wrong, choose another)."),
            step("wrong", "On purpose, learn it with the wrong kind (relative offset for a Mackie encoder).", None,
                 [txt("failmode", "What the tempo does", long=True)], status=False),
            step("generic", "If you have a generic controller: with one of its knobs use <b>absolute</b>, and one of its endless encoders if it has any.",
                 "Both work.", [txt("generic_note", "Notes")]),
        ]),
        page("D2 · Detect, layers, lights", [
            step("detect", "Click <b>Detect</b> next to Tempo's kind; turn the encoder slowly 4 clicks right, then 4 left.",
                 "A message \"… counts relative, X\" and the kind changes (compare X with the table in the plan's Appendix B). On an absolute knob: "
                 "it says it could not tell and shows the numbers."),
            step("layer", "<b>Add layer…</b>, type <code>C</code>, <b>Learn its button</b>, press a free button (a button that does something is refused, with a "
                 "reason). Assign something on it, switch to it on the device. <b>Delete layer</b> (asks twice).",
                 "The layer appears next to A and B and works; deleting removes it with its assignments."),
            step("light", "Open <b>Lights and rings</b>. For Stop: <b>Add light</b>, press the program's own button, watch the device. For an encoder: "
                 "<b>Add ring</b>, change the tempo (on Mackie devices the ring cc is not the encoder's: the Mini uses 48 to 55).",
                 "The LED and the ring follow.", [txt("light_nums", "Which numbers a light or ring needed", long=True)]),
        ]),
        page("E and F · The channel, and clean-up", [
            step("channel", "Tick <b>Limit a learned control to the MIDI channel it sends on</b>, learn a button, press it.",
                 "The row shows <code>ch N</code> next to the number and it works."),
            step("passes", "(Develop) In the table of actions find the row <b>Passes</b>; learn it on an encoder.", "It learns like the others; "
                 "turning it steps the passes box."),
            step("cleanup", "Delete every \"Test\" preset; choose <b>Behringer X-Touch Mini</b> again.", "Clean.",
                 [txt("hang", "Any case where Learn picked up the wrong message, took two presses, or waited forever", long=True)]),
        ]),
    ],
)

C3 = check(
    "C3", "C. Controllers", "Unplugging and plugging in (#13, HW-8)", ["#13"], "any controller", "10 min", "closing HW-8",
    "<p>The program looks for the controller's port every two seconds. It must notice a pull and a plug without freezing.</p>",
    ["The Mini preset chosen, the controller <b>unplugged</b>, a score loaded."],
    [page("Steps", [
        step("start", "Start with the controller unplugged.", "The top bar shows the controller as missing (red)."),
        step("plug", "Plug it in; press a button.", "Within a few seconds the dot turns green and the status says connected; the monitor shows the press.",
             [num("seconds", "Seconds until green", "s")]),
        step("pull", "Pull the cable <b>while the program runs</b>. Plug it in again. Repeat three times.",
             "The dot turns red within a few seconds, no freeze, no crash; it connects again by itself.",
             [txt("status", "What the status line says")]),
        step("take", "Pull the cable <b>while a take records</b> (or Listen plays).", "The take continues or stops cleanly; nothing hangs.",
             [choice("take_res", "It", ["continued", "stopped cleanly", "hung or misbehaved"])]),
        step("manage", "Pull it while the <b>Manage</b> window is open and learning waits.", "The window leaves learning mode or says the controller is gone."),
        step("port", "Plug it into <b>another USB port</b> (Windows names ports differently, e.g. \"X-TOUCH MINI\" vs \"2- X-TOUCH MINI\").",
             "The program still finds it.", [txt("portname", "The port name shown in the Port list, if it did not")]),
    ])],
)

_COMPACT_RES = [
    row("f1", "faders 1 to 8: <code>ch N · fader</code>, N = fader number", "volume of Kick, Snare, Hi-hat, Tom 1, Tom 2, Tom 3/4, Crash, Ride in Listen"),
    row("f9", "fader 9 (main)", "<code>ch 9 · fader</code>; music volume"),
    row("rec", "strip REC buttons", "notes 0 to 7; plays a hit of the group"),
    row("solo", "strip SOLO buttons", "notes 8 to 15; solo the group (light follows)"),
    row("mute", "strip MUTE buttons", "notes 16 to 23; mute the group (light follows)"),
    row("sel", "SELECT row, left to right", "notes 24 to 31: Shift, Click, Notes, Metronome, Tap tempo, Loop worst bar, Discard take, Next tab"),
    row("enc", "top encoders: turn, then push", "cc 16 to 23 (turn), notes 32 to 39 (push): tempo, first bar, last bar, click volume, count-in, bars per row, (unused), recent scores"),
    row("tr", "transport buttons", "rewind 91, fast forward 92, stop 93, play 94, record 95, cycle 86"),
    row("light", "lights and rings", "a light that follows Click, record, mute and solo; a ring around encoder 1 that follows the tempo"),
]

C4 = check(
    "C4", "C. Controllers", "X-Touch Compact: the preset, the unbound controls, the picture (#3, #5, #4)", ["#3", "#5", "#4"],
    "the X-Touch Compact in MC mode", "45 min", "the Compact preset",
    "<p>The Compact preset is based on the Mackie spec only; none of it was ever tried on the device. Nine faders (eight strips and the "
    "main), eight encoders top left, eight rotary encoders on the right side, three rows of strip buttons (REC, SOLO, MUTE) and a SELECT row, "
    "six transport buttons and two LAYER buttons. " + MONITOR_HELP + "</p>",
    CONTROLLER_PREP + ["Choose the preset <b>Behringer X-Touch Compact</b>. If the strip buttons show <code>note 0</code> to <code>note 23</code> "
                       "you have the right mode."],
    [
        page("HW-3 · The preset against the device", [
            step("hw3", "Press everything once and compare with the monitor.", None, [table("hw3", "Controls", SAW, _COMPACT_RES)], status=False),
            step("order", "Write the order in which the transport buttons are printed on the device, left to right, top to bottom.", None,
                 [txt("transport_order", "Order and notes")], status=False),
            step("pickup", "Load a score, change the tempo with the mouse, then touch fader 9 (music volume).",
                 "The fader does <b>not</b> jump to the program's value; it takes over only when you move it past the value shown (pickup).",
                 [choice("pickup_feel", "Feels", ["natural", "the value jumps when I touch the fader"])]),
        ]),
        page("HW-5 · The controls the preset leaves unbound", [
            step("side", "Turn each of the <b>eight rotary encoders on the right</b>; push each.", None,
                 [txt("side_enc", "For each: cc number, values, push note (Appendix B of the plan tells how to read them)", long=True)], status=False),
            step("layers", "Press <b>LAYER A</b> and <b>LAYER B</b>. If a LAYER button changes what all other controls send afterwards, write the new numbers "
                 "for one fader, one encoder and one button.", None, [txt("layer_msgs", "Messages and new numbers", long=True)], status=False),
            step("f9btn", "The button under the ninth fader, and any other control not listed (display buttons, a jog wheel).", None,
                 [txt("other_ctl", "Name or position, message, value range", long=True)], status=False),
        ]),
        page("HW-4 · The picture", [
            step("pic", "Click the controller name in the top bar and compare: the order of the six transport buttons; the SELECT row and strip numbers "
                 "(1 to 8, main fader on the right); the eight top encoders, the eight side encoders, the LAYER buttons; each label against what the control did above.",
                 "The picture looks like the device.", [txt("diff", "Differences", long=True), attach("photo", "A photo of the device next to the help screen")]),
        ]),
    ],
)

_GENERIC = [
    ("lc", "Novation Launch Control XL", "Factory template selected. Top row of knobs cc 13 to 20; faders cc 77 to 84; track focus/control buttons "
     "(notes 41 to 44, 57 to 60, 73 to 76, 89 to 92); eight buttons on the right cc 104 to 111. Which template is lit (1 to 8) and whether the numbers "
     "change between templates is worth a note."),
    ("nk", "Korg nanoKONTROL2", "CC mode (hold SET MARKER and CYCLE while plugging in). Faders cc 0 to 7, knobs cc 16 to 23, S buttons cc 32 to 39, M cc 48 to 55, "
     "R cc 64 to 71, the transport, track and marker buttons. Buttons send 127 on press and 0 on release: confirm."),
    ("mpk", "Akai MPK Mini", "Program 1 selected. Which set of knob numbers moves (cc 17 to 24 or cc 70 to 77)? <b>Write which; the other can be deleted from the preset.</b> "
     "Pad notes: bank A, pads 1 to 8. Does PROG CHANGE or the pad banks change what the pads send?"),
    ("bs", "Arturia BeatStep", "The first one, not the Pro; Control mode (the BeatStep's own mode). The 16 knobs (cc numbers), the big knob (cc 7), the 16 pads "
     "(notes 44 to 59; which numbers are the top row and which the bottom row), and the other buttons."),
]

C5 = check(
    "C5", "C. Controllers", "Generic MIDI controllers (#6, HW-6)", ["#6"], "each controller you own (mark the others skipped)", "15 min each",
    "the four generic presets",
    "<p>The four presets were written from memory and a web search. Confirmed only: Launch Control XL knob 1 = cc 13; BeatStep knobs 1 and 2 = cc 10 and cc 74; "
    "nanoKONTROL2 record = cc 64. Everything else is a guess, and the MPK Mini binds <b>two</b> ranges of knobs because sources disagree. " + MONITOR_HELP + "</p>",
    ["The develop build; <i>Settings → Controller</i> with the monitor in view."],
    [page(name, [step(cid, "<b>1.</b> Put it in the right mode and choose its preset (if the Port list does not show it, pick it by hand and note the exact name). "
                      "<b>2.</b> Press / turn / move <b>every control</b> one at a time and read the monitor: <code>→ action</code> means the number was right, "
                      "<code>(not bound)</code> means the preset has a different number (the Manage window lists the preset's assignments as a checklist). "
                      "<b>3.</b> Knobs and faders: does the value run 0 to 127 over the whole travel, and does it not jump? "
                      "<b>4.</b> Endless encoders: the kind (Appendix B of the plan). <b>5.</b> Pads: a velocity 0 or note-off must not trigger the action twice. "
                      "<br><b>Specific to this device:</b> " + note,
                      "Every control is bound, or you have its real number. Mark <i>skipped</i> if you do not own it.",
                      [txt(cid + "_port", "Port name shown"),
                       txt(cid + "_unbound", "Every <code>(not bound)</code> control with its name on the device and the real number", long=True),
                       choice(cid + "_kind", "Endless encoders", ["none", "mackie", "twos", "offset", "signbit2", "absolute knobs only"]),
                       txt(cid + "_notes", "Other notes", long=True)])]) for cid, name, note in _GENERIC],
)

CONTROLLER_CHECKS = [C1, C2, C3, C4, C5]
