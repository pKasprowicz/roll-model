use std::cell::{Cell, RefCell};

use super::*;
use crate::analysis::expected_notes;
use crate::analysis::Expected;
use crate::config::Passes;
use crate::config::Subdivision;
use crate::import::{import_bytes, ImportOptions};
use crate::log::Log;
use crate::score::Dynamic;
use crate::synth::SAMPLE_RATE;
use crate::units::Seconds;

fn note(lane: Lane, t: f64) -> Expected {
    Expected { note_idx: 0, t: Seconds(t), lane, dynamic: Dynamic::Normal, grace: false, hand: None, hold: None }
}

#[derive(Debug, PartialEq)]
enum Ev {
    AudioClick(ClickLevel, f32),
    MidiClick(ClickLevel),
    AudioDrum(Lane, f32),
    MidiDrum(u8, u8),
    Clock(ClockMsg),
    MusicEnded,
}

#[derive(Default)]
struct Fake {
    events: Vec<Ev>,
}

impl Sink for Fake {
    fn audio_click(&mut self, level: ClickLevel, volume: f32, _: Instant) {
        self.events.push(Ev::AudioClick(level, volume));
    }
    fn midi_click(&mut self, level: ClickLevel, _: Instant) {
        self.events.push(Ev::MidiClick(level));
    }
    fn audio_drum(&mut self, lane: Lane, gain: f32, _: Instant) {
        self.events.push(Ev::AudioDrum(lane, gain));
    }
    fn midi_drum(&mut self, note: u8, velocity: u8, _: Instant) {
        self.events.push(Ev::MidiDrum(note, velocity));
    }
    fn midi_clock(&mut self, msg: ClockMsg, _: Instant) {
        self.events.push(Ev::Clock(msg));
    }
    fn music_ended(&mut self) {
        self.events.push(Ev::MusicEnded);
    }
}

fn opts() -> PlayOptions {
    PlayOptions {
        audio: true,
        engine: None,
        sounds_dir: None,
        click_audio: true,
        midi_port: None,
        midi_drums: true,
        drum_channel: 10,
        click_midi: true,
        click_note: 76,
        click_channel: 10,
        midi_delay: Duration::ZERO,
        drum_notes: [(Lane::Kick, 36), (Lane::Snare, 38)].into_iter().collect(),
        ramp: Ramp::default(),
        clock: Some(ClockOptions { start: crate::config::ClockStart::CountIn, position: false }),
        label: "test",
        log: Log::default(),
    }
}

fn click(t: f64) -> Cue {
    Cue { t, sound: Sound::Click { level: ClickLevel::Beat } }
}

fn drum(lane: Lane, t: f64) -> Cue {
    Cue { t, sound: Sound::Drum { lane, velocity: 90 } }
}

fn play(cue: &Cue, opts: &PlayOptions, control: &SoundSwitches) -> Vec<Ev> {
    let mut sink = Fake::default();
    dispatch(cue, Instant::now(), opts, control, &mut sink);
    sink.events
}

#[test]
fn click_switch_mutes_the_music_but_not_the_count_in() {
    let (o, c) = (opts(), SoundSwitches::new());
    c.set_click_volume(0.4);
    assert_eq!(play(&click(0.0), &o, &c), [Ev::MidiClick(ClickLevel::Beat), Ev::AudioClick(ClickLevel::Beat, 0.4)]);
    c.set_click(false);
    assert!(play(&click(0.0), &o, &c).is_empty(), "silenced during the music");
    assert!(play(&click(2.0), &o, &c).is_empty());
    assert_eq!(play(&click(-0.5), &o, &c).len(), 2, "the count-in still sounds");
    c.set_click(true);
    assert_eq!(play(&click(2.0), &o, &c).len(), 2, "and it comes back");
}

#[test]
fn click_goes_only_where_it_is_routed() {
    let (mut o, c) = (opts(), SoundSwitches::new());
    o.click_midi = false;
    assert_eq!(play(&click(0.0), &o, &c), [Ev::AudioClick(ClickLevel::Beat, 0.5)]);
    o.click_audio = false;
    assert!(play(&click(0.0), &o, &c).is_empty());
}

#[test]
fn notes_switch_gives_a_click_track() {
    let (o, c) = (opts(), SoundSwitches::new());
    c.set_notes(false);
    assert!(play(&drum(Lane::Kick, 0.0), &o, &c).is_empty());
    assert_eq!(play(&click(0.0), &o, &c).len(), 2, "the click keeps going");
    c.set_notes(true);
    assert_eq!(play(&drum(Lane::Kick, 0.0), &o, &c).len(), 2);
}

#[test]
fn instrument_gain_scales_the_sound_and_mutes() {
    let (o, c) = (opts(), SoundSwitches::new());
    c.set_volume(0.5);
    c.set_lane_gain(Lane::Kick, 0.5);
    let full = velocity_gain(90);
    let ev = play(&drum(Lane::Kick, 0.0), &o, &c);
    assert_eq!(ev[0], Ev::MidiDrum(36, 45), "MIDI velocity is scaled by the gain");
    match ev[1] {
        Ev::AudioDrum(Lane::Kick, g) => assert!((g - 0.5 * 0.5 * full).abs() < 1e-6, "{g}"),
        ref other => panic!("{other:?}"),
    }
    // Another instrument is unaffected, and a muted one is silent on both outputs.
    assert_eq!(play(&drum(Lane::Snare, 0.0), &o, &c)[0], Ev::MidiDrum(38, 90));
    c.set_lane_gain(Lane::Snare, 0.0);
    assert!(play(&drum(Lane::Snare, 0.0), &o, &c).is_empty());
    // A boost cannot push the MIDI velocity past 127.
    c.set_lane_gain(Lane::Kick, 3.0);
    assert_eq!(play(&drum(Lane::Kick, 0.0), &o, &c)[0], Ev::MidiDrum(36, 127));
}

#[test]
fn drums_follow_the_output_switches() {
    let (mut o, c) = (opts(), SoundSwitches::new());
    o.midi_drums = false;
    assert!(matches!(play(&drum(Lane::Kick, 0.0), &o, &c)[..], [Ev::AudioDrum(Lane::Kick, _)]));
    o.audio = false;
    assert!(play(&drum(Lane::Kick, 0.0), &o, &c).is_empty());
    o.midi_drums = true;
    assert_eq!(play(&drum(Lane::Kick, 0.0), &o, &c), [Ev::MidiDrum(36, 90)]);
    // An instrument without a MIDI note is only heard on the sound card.
    o.audio = true;
    assert!(matches!(play(&drum(Lane::Ride, 0.0), &o, &c)[..], [Ev::AudioDrum(Lane::Ride, _)]));
}

#[test]
fn only_the_first_pass_has_the_count_in() {
    let cues = [click(-0.04), click(0.0), drum(Lane::Kick, 0.01)];
    assert_eq!(pass_cues(&cues, 0).count(), 3);
    assert_eq!(pass_cues(&cues, 1).count(), 2);
    assert_eq!(pass_cues(&cues, 7).count(), 2);
}

/// A clock that jumps: waiting moves it to the time waited for, and what a test wants to happen
/// "meanwhile" (looping switched off, a stop) runs when the clock passes its time. The scheduler
/// then runs through seconds of music in microseconds, the same every time, in a debug build too.
/// What a test wants to happen at a moment of the clock.
type Later<'a> = (Instant, Box<dyn FnOnce() + 'a>);

struct ManualClock<'a> {
    start: Instant,
    now: Cell<Instant>,
    later: RefCell<Vec<Later<'a>>>,
}

impl<'a> ManualClock<'a> {
    fn new() -> ManualClock<'a> {
        let start = Instant::now();
        ManualClock { start, now: Cell::new(start), later: RefCell::new(Vec::new()) }
    }

    /// Runs `action` when the clock reaches `after` past its start.
    fn at(&self, after: Duration, action: impl FnOnce() + 'a) {
        self.later.borrow_mut().push((self.start + after, Box::new(action)));
    }

    /// Moves to `t`, running what falls due on the way in order of time. `false` if `stop` was
    /// set by one of those, at which point the clock stays.
    fn advance_to(&self, t: Instant, stop: Option<&AtomicBool>) -> bool {
        loop {
            let due = {
                let mut later = self.later.borrow_mut();
                let next = later.iter().enumerate().filter(|(_, (at, _))| *at <= t).min_by_key(|(_, (at, _))| *at).map(|(i, _)| i);
                next.map(|i| later.remove(i))
            };
            let Some((at, action)) = due else { break };
            self.now.set(self.now.get().max(at));
            action();
            if stop.is_some_and(|s| s.load(Ordering::Relaxed)) {
                return false;
            }
        }
        self.now.set(self.now.get().max(t));
        true
    }
}

impl Clock for ManualClock<'_> {
    fn now(&self) -> Instant {
        self.now.get()
    }

    fn wait_until(&self, t: Instant, stop: &AtomicBool) -> bool {
        !stop.load(Ordering::Relaxed) && self.advance_to(t, Some(stop))
    }

    fn sleep(&self, duration: Duration) {
        self.advance_to(self.now.get() + duration, None);
    }
}

/// Runs the whole player loop on this thread, a little in the future, with a fake output.
fn run_fake(clock: &ManualClock, cues: &[Cue], pass_len: f64, control: &SoundSwitches, stop: &AtomicBool) -> Vec<Ev> {
    let mut sink = Fake::default();
    let zero = clock.now() + Duration::from_millis(60);
    run_with(&Run { zero, cues, pass_len, opts: &opts(), control, stop, tail: Duration::ZERO }, &mut sink, clock);
    sink.events
}

#[test]
fn one_pass_plays_everything_once_and_reports_done() {
    let c = SoundSwitches::new();
    let cues = [click(-0.02), drum(Lane::Kick, 0.0), click(0.02)];
    let ev = run_fake(&ManualClock::new(), &cues, 0.05, &c, &AtomicBool::new(false));
    assert_eq!(ev.len(), 2 + 2 + 2 + 1, "count-in click, kick on two outputs, click, and the end of the music");
    assert_eq!(ev.last(), Some(&Ev::MusicEnded));
    assert!(c.music_done());
}

#[test]
fn looping_repeats_until_switched_off_and_finishes_the_pass() {
    let c = SoundSwitches::new();
    c.set_passes(Passes::Unlimited);
    let cues = [click(-0.02), drum(Lane::Kick, 0.0), click(0.02)];
    let clock = ManualClock::new();
    clock.at(Duration::from_millis(255), || c.set_passes(Passes::ONCE));
    let ev = run_fake(&clock, &cues, 0.05, &c, &AtomicBool::new(false));
    let count_ins = ev.iter().filter(|e| matches!(e, Ev::MidiClick(_))).count();
    let kicks = ev.iter().filter(|e| matches!(e, Ev::MidiDrum(36, _))).count();
    assert!(kicks >= 3, "several passes: {kicks}");
    // Count-in click + one click per pass, all on MIDI: one more click than kicks.
    assert_eq!(count_ins, kicks + 1, "the count-in is played once, at the start");
    assert!(c.music_done());
}

#[test]
fn a_number_of_passes_plays_exactly_that_many_and_the_count_in_once() {
    for n in [1u32, 2, 3, 5] {
        let c = SoundSwitches::new();
        c.set_passes(Passes::Count(n));
        let cues = [click(-0.02), drum(Lane::Kick, 0.0), click(0.02)];
        let ev = run_fake(&ManualClock::new(), &cues, 0.05, &c, &AtomicBool::new(false));
        let kicks = ev.iter().filter(|e| matches!(e, Ev::MidiDrum(36, _))).count();
        assert_eq!(kicks, n as usize, "{n} passes");
        assert_eq!(ev.iter().filter(|e| matches!(e, Ev::MidiClick(_))).count(), n as usize + 1, "a click for each pass and the count-in");
        assert!(c.music_done() && ev.last() == Some(&Ev::MusicEnded));
    }
}

#[test]
fn the_number_of_passes_can_be_lowered_while_it_plays_and_the_pass_then_running_is_the_last() {
    let c = SoundSwitches::new();
    c.set_passes(Passes::Count(50));
    let clock = ManualClock::new();
    clock.at(Duration::from_millis(255), || c.set_passes(Passes::Count(2)));
    let ev = run_fake(&clock, &[drum(Lane::Kick, 0.0)], 0.05, &c, &AtomicBool::new(false));
    let kicks = ev.iter().filter(|e| matches!(e, Ev::MidiDrum(36, _))).count();
    assert!(kicks < 50, "it stopped well before the count was reached: {kicks}");
}

#[test]
fn stopping_ends_the_loop_at_once() {
    let c = SoundSwitches::new();
    c.set_passes(Passes::Unlimited);
    let stop = AtomicBool::new(false);
    let clock = ManualClock::new();
    clock.at(Duration::from_millis(150), || stop.store(true, Ordering::Relaxed));
    let ev = run_fake(&clock, &[drum(Lane::Kick, 0.0)], 0.05, &c, &stop);
    assert_eq!(clock.now(), clock.start + Duration::from_millis(150), "the loop ended at the moment of the stop");
    assert!(!ev.is_empty());
}

#[test]
fn cues_that_are_far_too_late_are_dropped() {
    let c = SoundSwitches::new();
    let mut sink = Fake::default();
    let clock = ManualClock::new();
    // Zero is a second in the past, so the early cues are long overdue.
    let zero = clock.now() - Duration::from_millis(1000);
    let cues = [drum(Lane::Kick, 0.0), drum(Lane::Kick, 0.5), drum(Lane::Snare, 1.05)];
    run_with(
        &Run { zero, cues: &cues, pass_len: 1.1, opts: &opts(), control: &c, stop: &AtomicBool::new(false), tail: Duration::ZERO },
        &mut sink,
        &clock,
    );
    assert!(sink.events.iter().all(|e| !matches!(e, Ev::MidiDrum(36, _))), "the overdue kicks are skipped");
    assert!(sink.events.iter().any(|e| matches!(e, Ev::MidiDrum(38, _))), "the snare, due in 50 ms, plays");
}

/// Mixes the drum cues into a buffer the way the player would, so the
/// sample, the timing and the velocity handling can be checked without a
/// sound card.
fn mix(cues: &[Cue], lead_sec: f64, volume: f32) -> Vec<f32> {
    let (kit, _) = Kit::load(
        cues.iter().filter_map(|c| match c.sound {
            Sound::Drum { lane, .. } => Some(lane),
            _ => None,
        }),
        None,
    );
    let mut out = Vec::new();
    for cue in cues {
        let Sound::Drum { lane, velocity } = cue.sound else { continue };
        let start = ((cue.t + lead_sec) * SAMPLE_RATE as f64).round() as usize;
        let sample = kit.sample(lane).unwrap();
        if out.len() < start + sample.len() {
            out.resize(start + sample.len(), 0.0);
        }
        for (i, s) in sample.iter().enumerate() {
            out[start + i] += s * volume * velocity_gain(velocity);
        }
    }
    out
}

#[test]
fn sample_score_renders_a_note_at_every_onset() {
    let score =
        import_bytes(include_bytes!("../../examples/basic_rock_beat.musicxml"), "basic_rock_beat.musicxml", &ImportOptions::default())
            .unwrap()
            .score;
    let expected = expected_notes(&score, 0, score.measures().len() - 1, 1.0);
    let clicks = score.click_track(0, score.measures().len() - 1, 1.0, 4, crate::score::Clicks::WithBeats);
    let all = cues(&expected, &clicks);
    let lead = 2.4; // one count-in bar at 100 BPM
    let out = mix(&all, lead, 1.0);

    // Nothing but clicks (which `mix` skips) before the first note.
    let first = (lead * SAMPLE_RATE as f64) as usize;
    assert!(out[..first].iter().all(|s| *s == 0.0));
    assert!(out.iter().all(|s| s.abs() <= 1.0), "the mix clips at full volume");

    // Every note starts audibly within 5 ms of its time.
    let window = (0.005 * SAMPLE_RATE as f64) as usize;
    for e in &expected {
        let at = ((e.t.0 + lead) * SAMPLE_RATE as f64).round() as usize;
        let peak = out[at..at + window].iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.02, "silent at {:.3}s for {:?}", e.t.0, e.lane);
    }
    // And the take is not far longer than the music plus the last ring-out.
    let last = expected.iter().map(|e| e.t.0).fold(0.0, f64::max) + lead;
    assert!(out.len() as f64 / (SAMPLE_RATE as f64) < last + 2.5);
}

#[test]
fn accents_are_louder_than_ghost_notes() {
    let mut accent = note(Lane::Snare, 0.0);
    accent.dynamic = Dynamic::Accent;
    let mut ghost = note(Lane::Snare, 0.0);
    ghost.dynamic = Dynamic::Ghost;
    let loud = mix(&cues(&[accent], &[]), 0.0, 1.0);
    let soft = mix(&cues(&[ghost], &[]), 0.0, 1.0);
    let peak = |v: &[f32]| v.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
    assert!(peak(&loud) > 2.0 * peak(&soft), "{} vs {}", peak(&loud), peak(&soft));
}

#[test]
fn a_ramp_makes_every_few_passes_faster_up_to_a_limit() {
    let r = Ramp { every: 2, step: 0.5 };
    assert_eq!((r.factor(0), r.factor(1), r.factor(2), r.factor(3), r.factor(4)), (1.0, 1.0, 1.5, 1.5, 2.0));
    assert_eq!(r.factor(1000), Ramp::MAX_FACTOR, "capped");
    assert_eq!(Ramp::default().factor(50), 1.0, "no ramp, no change");
    assert_eq!(Ramp { every: 2, step: 0.0 }.factor(50), 1.0);

    // Passes of 4 s: two at the start tempo, then 4/1.5 s each.
    let (pass, into) = r.locate(4.0, 8.0 + 1.0);
    assert_eq!(pass, 2);
    assert!((into - 1.5).abs() < 1e-9, "1 s real at 1.5 times is 1.5 s of music: {into}");
    assert!((r.base_seconds(4.0, 9.0) - 9.5).abs() < 1e-9);
    assert_eq!(r.base_seconds(4.0, -1.5), -1.5, "the count-in is not squeezed");
    // The limit: passes of 3 s at 3 times are 1 s long, however far on.
    let fast = Ramp { every: 1, step: 2.0 };
    let (pass, into) = fast.locate(3.0, 3.0 + 1.0 + 10.5);
    assert_eq!(pass, 2 + 10);
    assert!((into - 1.5).abs() < 1e-9, "{into}");
    // Without a ramp it is plain division.
    assert_eq!(Ramp::default().locate(4.0, 9.0), (2, 1.0));
    assert_eq!(Ramp::default().base_seconds(4.0, 9.0), 9.0);
}

struct Stamps<'a>(Vec<Instant>, &'a dyn Clock);

impl Sink for Stamps<'_> {
    fn audio_click(&mut self, _: ClickLevel, _: f32, _: Instant) {}
    fn midi_click(&mut self, _: ClickLevel, _: Instant) {}
    fn audio_drum(&mut self, _: Lane, _: f32, _: Instant) {}
    fn midi_drum(&mut self, _: u8, _: u8, _: Instant) {
        self.0.push(self.1.now());
    }
    fn midi_clock(&mut self, _: ClockMsg, _: Instant) {}
}

#[test]
fn the_player_squeezes_the_later_passes_of_a_ramp() {
    let c = SoundSwitches::new();
    c.set_passes(Passes::Unlimited);
    let clock = ManualClock::new();
    clock.at(Duration::from_millis(330), || c.set_passes(Passes::ONCE));
    let mut o = opts();
    // Passes of 100 ms, 50 ms, then 33 ms (the limit of three times).
    o.ramp = Ramp { every: 1, step: 1.0 };
    let mut sink = Stamps(Vec::new(), &clock);
    let zero = clock.now() + Duration::from_millis(40);
    run_with(
        &Run {
            zero,
            cues: &[drum(Lane::Kick, 0.0)],
            pass_len: 0.10,
            opts: &o,
            control: &c,
            stop: &AtomicBool::new(false),
            tail: Duration::ZERO,
        },
        &mut sink,
        &clock,
    );
    let gaps: Vec<f64> = sink.0.windows(2).map(|w| (w[1] - w[0]).as_secs_f64()).collect();
    assert!(gaps.len() >= 4, "{gaps:?}");
    assert!(gaps[1] < gaps[0] * 0.75, "the second pass is shorter than the first: {gaps:?}");
    assert!(gaps[2] < gaps[1] * 0.9, "and the third shorter again: {gaps:?}");
    assert!((gaps[3] - gaps[2]).abs() < 0.012, "at the limit the passes stop getting shorter: {gaps:?}");
}

/// A sink that wants its cues early, like the audio engine, and holds a note back like the MIDI queue.
struct Early<'a> {
    clock: &'a dyn Clock,
    lookahead: Duration,
    /// (the time a sound was meant for, the moment the sink was told).
    told: Vec<(Instant, Instant)>,
    due: Option<Instant>,
    flushed_at: Vec<(Instant, Instant)>,
    /// Goes back to a single pass once this many cues were handed over.
    stop_after: Option<(Arc<SoundSwitches>, usize)>,
}

impl Sink for Early<'_> {
    fn audio_click(&mut self, _: ClickLevel, _: f32, when: Instant) {
        self.told.push((when, self.clock.now()));
        self.due = Some(when + Duration::from_millis(20));
        if let Some((control, n)) = &self.stop_after {
            if self.told.len() >= *n {
                control.set_passes(Passes::ONCE);
            }
        }
    }
    fn midi_click(&mut self, _: ClickLevel, _: Instant) {}
    fn audio_drum(&mut self, _: Lane, _: f32, _: Instant) {}
    fn midi_drum(&mut self, _: u8, _: u8, _: Instant) {}
    fn midi_clock(&mut self, _: ClockMsg, _: Instant) {}
    fn lookahead(&self) -> Duration {
        self.lookahead
    }
    fn next_due(&self) -> Option<Instant> {
        self.due
    }
    fn flush(&mut self, now: Instant) {
        if let Some(due) = self.due.filter(|d| *d <= now) {
            self.flushed_at.push((due, now));
            self.due = None;
        }
    }
}

#[test]
fn a_sink_that_wants_its_cues_early_gets_them_ahead_of_their_time() {
    let clock = ManualClock::new();
    let mut sink = Early {
        clock: &clock,
        lookahead: Duration::from_millis(30),
        told: Vec::new(),
        due: None,
        flushed_at: Vec::new(),
        stop_after: None,
    };
    let zero = clock.now() + Duration::from_millis(100);
    run_with(
        &Run {
            zero,
            cues: &[click(0.0), click(0.2)],
            pass_len: 0.3,
            opts: &opts(),
            control: &SoundSwitches::new(),
            stop: &AtomicBool::new(false),
            tail: Duration::ZERO,
        },
        &mut sink,
        &clock,
    );
    assert_eq!(sink.told.len(), 2);
    for (when, told_at) in &sink.told {
        let ahead = when.saturating_duration_since(*told_at);
        assert!(ahead >= Duration::from_millis(20) && ahead <= Duration::from_millis(40), "told {ahead:?} ahead");
    }
    // The cue's own time is what the sink is given, not the moment it was handed over.
    assert!(sink.told[1].0 - sink.told[0].0 >= Duration::from_millis(199));
}

#[test]
fn what_a_sink_holds_back_is_sent_at_its_time_while_the_player_waits_for_the_next_cue() {
    let clock = ManualClock::new();
    let mut sink = Early {
        clock: &clock,
        lookahead: Duration::from_millis(30),
        told: Vec::new(),
        due: None,
        flushed_at: Vec::new(),
        stop_after: None,
    };
    let zero = clock.now() + Duration::from_millis(100);
    run_with(
        &Run {
            zero,
            cues: &[click(0.0), click(0.3)],
            pass_len: 0.4,
            opts: &opts(),
            control: &SoundSwitches::new(),
            stop: &AtomicBool::new(false),
            tail: Duration::ZERO,
        },
        &mut sink,
        &clock,
    );
    assert_eq!(sink.flushed_at.len(), 2);
    for (due, sent) in &sink.flushed_at {
        let late = sent.saturating_duration_since(*due);
        assert!(late < Duration::from_millis(10), "sent {late:?} after its time");
    }
}

#[test]
fn the_first_cue_of_a_looped_pass_is_handed_over_ahead_of_its_time_too() {
    // The bar of the metronome loops; its first click used to be handed over exactly at its time,
    // because the player waited for the end of the pass before it began the next one.
    let control = SoundSwitches::new();
    control.set_passes(Passes::Unlimited);
    let clock = ManualClock::new();
    let mut sink = Early {
        clock: &clock,
        lookahead: Duration::from_millis(30),
        told: Vec::new(),
        due: None,
        flushed_at: Vec::new(),
        stop_after: Some((control.clone(), 6)),
    };
    let zero = clock.now() + Duration::from_millis(100);
    run_with(
        &Run {
            zero,
            cues: &[click(0.0), click(0.1)],
            pass_len: 0.2,
            opts: &opts(),
            control: &control,
            stop: &AtomicBool::new(false),
            tail: Duration::ZERO,
        },
        &mut sink,
        &clock,
    );
    assert!(sink.told.len() >= 6, "{} cues", sink.told.len());
    for (i, (when, told_at)) in sink.told.iter().enumerate() {
        let ahead = when.saturating_duration_since(*told_at);
        assert!(ahead >= Duration::from_millis(20), "cue {i} was handed over only {ahead:?} ahead of its time");
    }
}

#[test]
fn midi_is_delayed_only_for_what_also_sounds_through_the_sound_card() {
    use crate::audio::EngineHandle;
    let (engine, _callback) = crate::audio::handle::channel(48_000, Instant::now());
    let both = PlayOptions { engine: Some(engine), midi_delay: Duration::from_millis(40), ..opts() };
    let ms = Duration::from_millis;
    assert_eq!(midi_delays(&both, true), (ms(40), ms(40)), "the click and the drums sound twice");
    assert_eq!(
        midi_delays(&PlayOptions { click_audio: false, ..both.clone() }, true),
        (Duration::ZERO, ms(40)),
        "a MIDI-only click is not moved"
    );
    assert_eq!(midi_delays(&PlayOptions { audio: false, ..both.clone() }, true), (ms(40), Duration::ZERO), "MIDI-only drums are not moved");
    assert_eq!(midi_delays(&both, false).0, Duration::ZERO, "no click in this run");
    assert_eq!(
        midi_delays(&PlayOptions { engine: None::<EngineHandle>, ..both }, true),
        (Duration::ZERO, Duration::ZERO),
        "no open output, nothing to line up with"
    );
}

fn clock_events(ev: &[Ev]) -> Vec<ClockMsg> {
    ev.iter().filter_map(|e| if let Ev::Clock(m) = e { Some(*m) } else { None }).collect()
}

#[test]
fn a_clock_cue_goes_out_only_when_the_clock_is_wanted() {
    let c = SoundSwitches::new();
    let cue = Cue { t: 0.0, sound: Sound::Clock(ClockMsg::Tick) };
    assert_eq!(play(&cue, &opts(), &c), [Ev::Clock(ClockMsg::Tick)]);
    let off = PlayOptions { clock: None, ..opts() };
    assert!(play(&cue, &off, &c).is_empty());
    c.set_click(false);
    c.set_notes(false);
    assert_eq!(play(&cue, &opts(), &c), [Ev::Clock(ClockMsg::Tick)], "the click and the notes switches do not mute the clock");
}

#[test]
fn a_run_sends_start_then_the_ticks_and_ends_with_the_end_of_the_music() {
    let c = SoundSwitches::new();
    let bar = with_clock(metronome_cues(600.0, 1, Subdivision::None, &[]).0, metronome_clock(600.0, 1));
    let ev = run_fake(&ManualClock::new(), &bar, 0.1, &c, &AtomicBool::new(false));
    let clock = clock_events(&ev);
    assert_eq!(clock.first(), Some(&ClockMsg::Start));
    assert_eq!(clock.iter().filter(|m| **m == ClockMsg::Tick).count(), 24, "a beat is 24 ticks");
    assert_eq!(ev.last(), Some(&Ev::MusicEnded), "the sink is told last, to stop the clock");
}

#[test]
fn a_looping_metronome_sends_start_once_and_goes_on_ticking() {
    let c = SoundSwitches::new();
    c.set_passes(Passes::Unlimited);
    let bar = with_clock(metronome_cues(600.0, 1, Subdivision::None, &[]).0, metronome_clock(600.0, 1));
    let clock = ManualClock::new();
    clock.at(Duration::from_millis(460), || c.set_passes(Passes::ONCE));
    let ev = run_fake(&clock, &bar, 0.1, &c, &AtomicBool::new(false));
    let messages = clock_events(&ev);
    assert_eq!(messages.iter().filter(|m| **m == ClockMsg::Start).count(), 1, "later passes do not start it again");
    assert!(messages.iter().filter(|m| **m == ClockMsg::Tick).count() >= 24 * 3, "several passes of ticks");
}

#[test]
fn stopping_a_run_tells_the_sink_so_the_clock_can_be_stopped() {
    let c = SoundSwitches::new();
    c.set_passes(Passes::Unlimited);
    let stop = AtomicBool::new(false);
    let clock = ManualClock::new();
    clock.at(Duration::from_millis(150), || stop.store(true, Ordering::Relaxed));
    let bar = with_clock(metronome_cues(600.0, 1, Subdivision::None, &[]).0, metronome_clock(600.0, 1));
    let ev = run_fake(&clock, &bar, 0.1, &c, &stop);
    assert_eq!(ev.last(), Some(&Ev::MusicEnded));
}

#[test]
fn a_take_like_run_with_a_clocked_count_in_sends_start_before_its_first_tick() {
    use crate::config::ClockStart;
    use crate::score::{Click, TempoMap};
    use crate::units::Quarters;
    let tempo = TempoMap::constant(1200.0); // fast: the count-in must start less than a quarter of a second before the run
    let opts_clock = ClockOptions { start: ClockStart::CountIn, position: false };
    let clicks: Vec<Click> = (0..4).map(|k| Click { t: Seconds(-0.05 * f64::from(4 - k)), accent: k == 0 }).collect();
    let clock = clock_cues(&tempo, Quarters(0.0), Quarters(2.0), 1.0, Quarters(4.0), &opts_clock);
    let cues = with_clock(click_cues(&clicks), clock);
    let c = SoundSwitches::new();
    let ev = run_fake(&ManualClock::new(), &cues, 0.2, &c, &AtomicBool::new(false));
    let clock = clock_events(&ev);
    assert_eq!(clock.first(), Some(&ClockMsg::Start), "{clock:?}");
    assert_eq!(clock.iter().filter(|m| **m == ClockMsg::Tick).count(), (4 + 2) * 24, "the count-in and the two quarters");
    assert_eq!(ev.last(), Some(&Ev::MusicEnded));
}

fn device_sink(log: Log) -> DeviceSink {
    DeviceSink {
        engine: None,
        run: 0,
        kit: BTreeMap::new(),
        clicks: None,
        midi: None,
        held: Vec::new(),
        clock_running: false,
        click_note: 76,
        click_channel: 9,
        drum_channel: 9,
        click_delay: Duration::ZERO,
        drum_delay: Duration::ZERO,
        errors: ErrorLog::default(),
        log,
        label: "take",
        ticks: 0,
        no_output_said: false,
    }
}

#[test]
fn a_run_says_in_the_log_what_the_clock_did_and_when_there_was_no_output_for_it() {
    let dir = roll_model_core::testing::TempDir::new("trace");
    let path = dir.path().join("roll-model.log");
    let mut sink = device_sink(Log::at(Some(path.clone())));
    let now = Instant::now();
    sink.midi_clock(ClockMsg::Start, now);
    for _ in 0..5 {
        sink.midi_clock(ClockMsg::Tick, now);
    }
    sink.music_ended();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("take: MIDI clock Start"), "{text}");
    assert!(text.contains("no MIDI output open"), "said, since the run had no output: {text}");
    assert_eq!(text.matches("no MIDI output open").count(), 1, "once");
    assert!(text.contains("MIDI clock Stop after 5 timing clocks"), "{text}");
}

#[test]
fn ticks_that_were_never_started_are_said_too() {
    let dir = roll_model_core::testing::TempDir::new("trace2");
    let path = dir.path().join("roll-model.log");
    let mut sink = device_sink(Log::at(Some(path.clone())));
    sink.midi_clock(ClockMsg::Tick, Instant::now());
    sink.music_ended();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("never started"), "{text}");
}
