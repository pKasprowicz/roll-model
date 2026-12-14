---
type: roll-model-owner-check-results
schema: 1
generated: 2026-12-14T15:10:18.147Z
session_date: 2026-12-14
checks: [B0b]
---

# Owner check results · 2026-12-14

> Written by `docs/owner-checks.html` from the owner's own answers. Every check below says its issues, its result, what the owner saw, the numbers, and
> the attachments (paths relative to this file). Checks not listed were not started. A machine-readable copy of everything is at the end.

## Session

- Date of the session: 2026-12-14
- Released build you used, if any (for example 0.10.5): 0.10.6
- Computer and Windows version: Windows 11
- Sound output (name) and how it is connected (wired, Bluetooth, USB interface): Sound via V31 connected over USB
- Devices connected: V31 firmware, controller models and modes, others: V31 connected

## B0b · The MIDI clock's Start at the first beat: silence during the count-in (#110)

- Issues: #110, #88
- Unblocks: the release 0.10.6
- **Result: PASS**
- Steps: 6 pass, 0 fail, 0 partial, 0 skipped, 0 not marked
- Set-up items done: 5 of 5

### Start at the first beat

- **PASS** start: Settings → Sound → Start = at the first beat of the music. Press ⏺ Record (R) and listen through the two count-in bars …
  - The V31 during the count-in was: silent
- **PASS** first: Play along. At the first beat of the music:
  - The V31 started: on the first beat
- **PASS** end: Let the take end by itself. Then record again and press Esc in the middle.
- **PASS** k: Record again and press K during the take.

### Start with the count-in, and Continue

- **PASS** countin: Start = with the count-in. Record a take.
- **PASS** position: Tick position. Record from a bar other than 1 (set Measures from, e.g., 3).

## Machine-readable copy

```json
{
 "schema": "roll-model-owner-results/1",
 "generated": "2026-12-14T15:10:18.147Z",
 "session": {
  "date": "2026-12-14",
  "develop_commit": "",
  "released": "0.10.6",
  "computer": "Windows 11",
  "audio": "Sound via V31 connected over USB",
  "devices": "V31 connected"
 },
 "checks": [
  {
   "id": "B0b",
   "title": "The MIDI clock's Start at the first beat: silence during the count-in (#110)",
   "issues": [
    "#110",
    "#88"
   ],
   "unblocks": "the release 0.10.6",
   "result": "PASS",
   "saw": "",
   "tally": {
    "pass": 6,
    "fail": 0,
    "partial": 0,
    "skipped": 0,
    "open": 0
   },
   "steps": [
    {
     "id": "start",
     "text": "Settings → Sound → Start = at the first beat of the music. Press ⏺ Record (R) and listen through the two count-in bars without playing.",
     "status": "pass",
     "note": "",
     "fields": {
      "silent": "silent"
     }
    },
    {
     "id": "first",
     "text": "Play along. At the first beat of the music:",
     "status": "pass",
     "note": "",
     "fields": {
      "starts": "on the first beat"
     }
    },
    {
     "id": "end",
     "text": "Let the take end by itself. Then record again and press Esc in the middle.",
     "status": "pass",
     "note": "",
     "fields": {}
    },
    {
     "id": "k",
     "text": "Record again and press K during the take.",
     "status": "pass",
     "note": "",
     "fields": {}
    },
    {
     "id": "countin",
     "text": "Start = with the count-in. Record a take.",
     "status": "pass",
     "note": "",
     "fields": {}
    },
    {
     "id": "position",
     "text": "Tick position. Record from a bar other than 1 (set Measures from, e.g., 3).",
     "status": "pass",
     "note": "",
     "fields": {}
    }
   ],
   "attachments": []
  }
 ]
}
```
