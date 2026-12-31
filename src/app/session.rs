//! The lifecycles of a take, Listen, an audition and the latency calibration: starting them, following them
//! every frame, and stopping them.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::analysis::{expected_notes, Window};
use crate::audio::HAS_AUDIO;
use crate::config::Passes;
use crate::control::SoundSwitches;
use crate::drums::Lane;
use crate::playback::{self, ClockOptions, Cue, PlayOptions, Player};
use crate::practice::Ramp;
use crate::score::Score;
use crate::score::{Click, Clicks};
use crate::units::{Quarters, Seconds};

use super::history::PastTake;
use super::take::{signed_secs, Plan, Run, Shown, StopReason, Take};
use super::{Calibration, DrumApp, Listen, ListenKey, Source, Tab, CLEAN_TAKE, RESTART_DELAY};

/// How long after a pass a hit is not yet taken as the tap that starts the next one.
const TAP_GUARD: Duration = Duration::from_millis(700);

/// Whether Listen begins with the count-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CountIn {
    With,
    Without,
}

pub(super) fn score_q(score: &Score, take: &Take, elapsed: Seconds) -> f64 {
    take.q_at(score, elapsed).0
}

/// What stopping a take came to.
pub(super) enum TakeOutcome {
    /// No take was running.
    NoTake,
    /// It was stopped before a note was due, so there is nothing to grade.
    NothingDue,
    /// Graded: the line that sums it up, and the tempo of a clean take of a rudiment.
    Graded { summary: String, clean_bpm: Option<f64> },
}

/// What a start is to make heard.
#[derive(Clone, Copy)]
pub(super) enum Heard {
    /// Listen: the music and its click.
    Playback,
    /// The metronome.
    Click,
    /// One instrument on its own.
    Instruments,
}

/// What to tell the player when nothing is switched on to make `what` audible.
pub(super) fn nothing_audible(opts: &PlayOptions, what: Heard) -> Option<String> {
    // A device that follows the clock is reason enough to start the click or the music.
    let clicks = opts.click_audio || opts.click_midi || opts.clock.is_some();
    let instruments = opts.audio || opts.midi_drums;
    let audible = match what {
        Heard::Playback => instruments || clicks,
        Heard::Click => clicks,
        Heard::Instruments => instruments,
    };
    if audible {
        return None;
    }
    let (switched_off, no_output) = match what {
        Heard::Playback => (
            "Playback is switched off: enable a sound output on the Sound page of Settings.",
            "This build has no sound output: send playback to a MIDI output on the Sound page of Settings.",
        ),
        Heard::Click => (
            "The click is switched off: enable it under Metronome on the Sound page of Settings.",
            "This build has no sound output: send the click to a MIDI output on the Sound page of Settings.",
        ),
        Heard::Instruments => (
            "Switch on a sound output for Listen on the Sound page of Settings to hear the instruments.",
            "This build has no sound output: send the instruments to a MIDI output on the Sound page of Settings.",
        ),
    };
    Some(if HAS_AUDIO { switched_off } else { no_output }.into())
}

/// The MIDI clock of a run of `plan` (Listen's or a take's): the ticks of the count-in and of the measures
/// it plays, and its Start, in seconds from the first beat.
fn plan_clock(score: &Score, plan: &Plan, clock: &ClockOptions) -> Vec<Cue> {
    let first = &score.measures()[plan.from];
    let count_in = Quarters(first.beat_q().0 * plan.count_in_beats as f64);
    playback::clock_cues(&score.tempo, first.start_q, score.measures()[plan.to].end_q(), plan.scale, count_in, clock)
}

impl DrumApp {
    /// A run of clicks only (a take's count-in and clicks, a calibration), through the click outputs of the settings,
    /// and the MIDI clock when it is wanted.
    pub(super) fn click_run_options(&self, label: &'static str) -> PlayOptions {
        let c = &self.cfg;
        PlayOptions {
            audio: false,
            engine: self.audio.handle(),
            sounds_dir: None,
            click_audio: c.click_audio && HAS_AUDIO,
            midi_port: (c.click_midi || c.midi_clock).then(|| c.midi_out_port.clone()),
            midi_drums: false,
            drum_channel: c.playback_channel,
            click_midi: c.click_midi,
            click_note: c.click_note,
            click_channel: c.click_channel,
            midi_delay: self.output_delay(),
            drum_notes: BTreeMap::new(),
            ramp: Ramp::default(),
            clock: self.clock_options(),
            label,
            log: self.log.clone(),
        }
    }

    /// The calibration measures the whole delay of the click, so its MIDI click is not moved, and it sends no
    /// clock: only the click opens the MIDI output for it.
    fn calibration_options(&self) -> PlayOptions {
        PlayOptions {
            midi_delay: Duration::ZERO,
            clock: None,
            midi_port: self.cfg.click_midi.then(|| self.cfg.midi_out_port.clone()),
            ..self.click_run_options("calibration")
        }
    }

    /// How long the sound takes through the computer's output: the latency compensation, when it is meant
    /// for this engine (see `Config::display_delay`), and only while the output is open. The screen and the
    /// MIDI notes that sound together with the audio are shifted by it.
    pub(super) fn output_delay(&self) -> Duration {
        if !self.audio.is_open() {
            return Duration::ZERO;
        }
        Duration::from_secs_f64(self.cfg.display_delay(crate::audio::ENGINE_GENERATION))
    }

    /// Copies the settings that can change while sound is playing into the
    /// controls the sound threads read.
    pub(super) fn sync_control(&mut self) {
        let o = self.opts();
        let (click, passes, click_volume) = (o.click, o.passes, o.click_volume);
        let c = self.playback.control();
        c.set_notes(self.practice.notes);
        c.set_click(click);
        c.set_passes(passes);
        c.set_volume(self.cfg.playback_volume);
        c.set_click_volume(click_volume);
        for lane in Lane::ALL {
            c.set_lane_gain(lane, self.cfg.effective_gain(self.playback.solo(), lane));
        }
        // The clicks of a take follow the click switch and volume, and are one pass whatever `passes` says.
        let t = self.playback.take_control();
        t.set_click(click);
        t.set_click_volume(click_volume);
        t.set_passes(Passes::ONCE);
        // The free metronome always clicks and goes on until stopped.
        let m = self.metro_run.control();
        m.set_click(true);
        m.set_passes(Passes::Unlimited);
        m.set_click_volume(self.cfg.metro_volume);
        // An instrument played from the mixer sounds at its own gain even when muted there.
        let a = self.playback.audition_control();
        a.set_volume(self.cfg.playback_volume);
        for lane in Lane::ALL {
            a.set_lane_gain(lane, self.cfg.gain_of(lane));
        }
    }

    /// Timing for the selected measures at the chosen tempo, starting now:
    /// half a second of lead (the sound device needs time to open), then the
    /// count-in if wanted, then the music. The click track always has the
    /// beat clicks of the music; the click switch decides whether they sound.
    pub(super) fn plan_run(&self, count_in: bool) -> Option<Plan> {
        let score = self.practice.score.as_ref()?;
        if score.measures().is_empty() {
            return None;
        }
        let from = self.practice.range_from.min(score.measures().len() - 1);
        let to = self.practice.range_to.clamp(from, score.measures().len() - 1);
        let m0 = &score.measures()[from];
        let written = score.tempo.bpm_at(m0.start_q);
        let scale = self.practice.tempo.scale(written);
        let bpm = written * scale;
        let beat_sec = Seconds(60.0 / bpm * m0.beat_q().0);
        let count_in_beats = if count_in { self.opts().count_in_bars * m0.beats } else { 0 };
        let lead = 0.5;
        let zero = Instant::now() + Duration::from_secs_f64(lead + count_in_beats as f64 * beat_sec.0);
        let t0 = score.tempo.q_to_sec(m0.start_q, scale);
        let end_sec = score.tempo.q_to_sec(score.measures()[to].end_q(), scale) - t0;
        let clicks = score.click_track(from, to, scale, count_in_beats, Clicks::WithBeats);
        Some(Plan { from, to, scale, bpm, beat_sec, count_in_beats, zero, t0, end_sec, clicks })
    }

    /// Stops everything that makes sound by itself: a take, Listen and the metronome.
    pub(super) fn stop_all_sound(&mut self) {
        self.calibration = None;
        self.stop_take(StopReason::Aborted);
        self.stop_listen();
        self.stop_metro();
    }

    /// Starts a recording: the first of as many takes, one after the other, as `passes` says.
    pub(super) fn start_take(&mut self) {
        self.stop_all_sound();
        self.practice.run = Some(Run::new(self.opts().passes));
        self.history.runs += 1;
        self.begin_take();
        if !self.take_running() {
            self.practice.run = None;
        }
    }

    /// Begins the next take of the run, with its count-in, or the only one.
    fn begin_take(&mut self) {
        self.ensure_audio();
        self.sync_control();
        let label = self.practice_label();
        let window = if self.source == Source::Rudiments { Window::Adaptive } else { Window::Fixed };
        let Some(plan) = self.plan_run(true) else { return };
        let Some(score) = self.practice.score.as_ref() else { return };
        let expected = expected_notes(score, plan.from, plan.to, plan.scale);
        self.view.status = format!(
            "Recording {}measures {}–{} at {:.0} BPM",
            self.practice.run.as_ref().map(Run::pass_text).unwrap_or_default(),
            score.measures()[plan.from].number,
            score.measures()[plan.to].number,
            plan.bpm
        );
        let take = Take::start(self.history.started + 1, label, window, &plan, expected, &self.cfg.tol);
        let opts = self.click_run_options("take");
        let mut cues = playback::click_cues(&plan.clicks);
        if let Some(clock) = opts.clock.as_ref() {
            cues = playback::with_clock(cues, plan_clock(score, &plan, clock));
        }
        self.take_clicks = Some(Player::start(plan.zero, cues, plan.end_sec.0, opts, self.playback.take_control().clone()));
        self.history.started += 1;
        self.practice.take = Some(take);
    }

    pub(super) fn play_options(&self) -> PlayOptions {
        let c = &self.cfg;
        PlayOptions {
            audio: c.playback_audio && HAS_AUDIO,
            engine: self.audio.handle(),
            sounds_dir: self.paths.sounds_dir(),
            click_audio: c.click_audio && HAS_AUDIO,
            midi_port: (c.playback_midi || c.click_midi || c.midi_clock).then(|| c.midi_out_port.clone()),
            midi_drums: c.playback_midi,
            drum_channel: c.playback_channel,
            click_midi: c.click_midi,
            click_note: c.click_note,
            click_channel: c.click_channel,
            midi_delay: self.output_delay(),
            drum_notes: Lane::ALL.iter().filter_map(|l| c.note_map.playback_note(*l).map(|n| (*l, n))).collect(),
            ramp: self.listen_ramp(),
            clock: self.clock_options(),
            label: "listen",
            log: self.log.clone(),
        }
    }

    /// The MIDI clock, when the settings ask for it.
    pub(super) fn clock_options(&self) -> Option<ClockOptions> {
        let c = &self.cfg;
        c.midi_clock.then_some(ClockOptions { start: c.midi_clock_start, position: c.midi_clock_position })
    }

    /// The tempo of the practice as a factor of the written tempo at the start of the selected bars.
    pub(super) fn practice_scale(&self) -> f64 {
        let written = self
            .practice
            .score
            .as_ref()
            .filter(|s| !s.measures().is_empty())
            .map_or(100.0, |s| s.tempo.bpm_at(s.measures()[self.practice.range_from.min(s.measures().len() - 1)].start_q));
        self.practice.tempo.scale(written)
    }

    /// The tempo ramp of Listen: `ramp_percent` points of the written tempo every `ramp_passes` passes.
    pub(super) fn listen_ramp(&self) -> Ramp {
        let c = self.opts();
        // The tempo as per cent of the written one, whatever unit it is set in.
        let percent = self.practice_scale() * 100.0;
        if c.ramp_percent == 0 || percent <= 0.0 {
            return Ramp::default();
        }
        Ramp { every: c.ramp_passes, step: c.ramp_percent as f64 / percent }
    }

    /// Plays the selected measures at the chosen tempo, with the count-in and
    /// click a take would have, so the drummer can hear them first.
    pub(super) fn start_listen(&mut self) {
        self.begin_listen(if self.opts().listen_count_in { CountIn::With } else { CountIn::Without });
    }

    pub(super) fn begin_listen(&mut self, count_in: CountIn) {
        self.stop_all_sound();
        self.ensure_audio();
        self.playback.cancel_restart();
        let opts = self.play_options();
        if let Some(message) = nothing_audible(&opts, Heard::Playback) {
            self.view.error = Some(message);
            return;
        }
        let ramp = opts.ramp;
        self.sync_control();
        let Some(plan) = self.plan_run(count_in == CountIn::With) else { return };
        let Some(score) = self.practice.score.as_ref() else { return };
        let expected = expected_notes(score, plan.from, plan.to, plan.scale);
        self.view.status = if expected.is_empty() {
            "There are no notes in the selected measures; only the click plays.".into()
        } else {
            format!(
                "Listening to measures {}–{} at {:.0} BPM",
                score.measures()[plan.from].number,
                score.measures()[plan.to].number,
                plan.bpm
            )
        };
        let mut cues = playback::cues(&expected, &plan.clicks);
        if let Some(clock) = opts.clock.as_ref() {
            cues = playback::with_clock(cues, plan_clock(score, &plan, clock));
        }
        let player = Player::start(plan.zero, cues, plan.end_sec.0, opts, self.playback.control().clone());
        let listen = Listen {
            zero: plan.zero,
            tempo_scale: plan.scale,
            t0: plan.t0,
            end_sec: plan.end_sec,
            beat_sec: plan.beat_sec,
            count_in_beats: plan.count_in_beats,
            ramp,
            key: ListenKey { from: plan.from, to: plan.to, tempo: self.practice.tempo.value().round() as i32, score_gen: self.score_gen },
        };
        self.playback.begin(player, listen);
    }

    /// Stops at once, also cutting off cymbals that are still ringing.
    pub(super) fn stop_listen(&mut self) {
        self.playback.stop();
    }

    /// The range and tempo Listen would start with now.
    pub(super) fn listen_signature(&self) -> Option<ListenKey> {
        let n = self.practice.score.as_ref()?.measures().len();
        if n == 0 {
            return None;
        }
        let from = self.practice.range_from.min(n - 1);
        Some(ListenKey {
            from,
            to: self.practice.range_to.clamp(from, n - 1),
            tempo: self.practice.tempo.value().round() as i32,
            score_gen: self.score_gen,
        })
    }

    pub(super) fn update_listen(&mut self) {
        let polled = self.playback.poll(self.listen_signature(), Instant::now(), RESTART_DELAY);
        if polled.restart {
            self.begin_listen(CountIn::Without);
            return;
        }
        if polled.finished {
            self.view.status = match self.opts().passes {
                Passes::Count(n) if n > 1 => format!("Listen finished: {n} passes"),
                _ => "Listen finished".to_string(),
            };
        }
        self.report_sound_errors(polled.errors);
    }

    /// Shows the problems the sound threads ran into: all of them go to the log, and the first one
    /// is on the screen, with how many more there are.
    pub(super) fn report_sound_errors(&mut self, errors: Vec<String>) {
        for e in &errors {
            self.log.line(e);
        }
        let mut errors = errors.into_iter();
        if let Some(first) = errors.next() {
            let more = errors.count();
            self.view.error = Some(if more == 0 { first } else { format!("{first} (and {more} more problems, see the log)") });
        }
    }

    /// Shows the problems the engine and the click thread of a take or a calibration ran into.
    pub(super) fn show_sound_errors(&mut self) {
        let mut errors = self.audio.take_errors();
        if let Some(m) = self.take_clicks.as_ref() {
            errors.extend(m.take_errors());
        }
        if let Some(c) = self.calibration.as_ref() {
            errors.extend(c.clicks.take_errors());
        }
        self.report_sound_errors(errors);
    }

    /// "bar 3 · beat 2", or the count-in, for the label next to the Listen button.
    pub(super) fn listen_position(&self) -> Option<String> {
        let l = self.playback.listen()?;
        let score = self.practice.score.as_ref()?;
        let elapsed = signed_secs(self.shown_now(), l.zero);
        if elapsed < Seconds::ZERO {
            let left = (-elapsed / l.beat_sec).ceil() as u32;
            return Some(if left > l.count_in_beats { "starting…".into() } else { format!("count-in {left}") });
        }
        let (pass, e) = l.ramp.locate(l.end_sec.0, elapsed.0);
        let q = score.tempo.sec_to_q(Seconds(e) + l.t0, l.tempo_scale);
        let m = &score.measures()[score.measure_at(q)?];
        let beat = (((q - m.start_q) / m.beat_q()).floor() as u32 + 1).min(m.beats);
        let mut text = format!("bar {} · beat {}", m.number, beat);
        if l.ramp.every > 0 {
            text.push_str(&format!(" · {:.0} %", l.tempo_scale * 100.0 * l.ramp.factor(pass)));
        }
        Some(text)
    }

    /// The moment the screen shows: the playhead, the beat lights and the count-in are drawn for it. With
    /// the sound coming through the computer it is one output delay (the latency compensation) behind
    /// the clock, so the picture and the sound agree; grading always uses the clock itself.
    pub(super) fn shown_now(&self) -> Instant {
        let now = Instant::now();
        now.checked_sub(self.output_delay()).unwrap_or(now)
    }

    /// The playhead of Listen, in quarter notes; it wraps around while looping.
    pub(super) fn listen_playhead(&self) -> Option<f64> {
        let l = self.playback.listen()?;
        let score = self.practice.score.as_ref()?;
        let elapsed = signed_secs(self.shown_now(), l.zero);
        let (_, e) = l.ramp.locate(l.end_sec.0, elapsed.0);
        Some(score.tempo.sec_to_q(Seconds(e) + l.t0, l.tempo_scale).0)
    }

    /// Plays one instrument on its own so it can be heard (and tuned) without a score.
    pub(super) fn audition(&mut self, lane: Lane) {
        self.ensure_audio();
        let opts = PlayOptions { label: "audition", ..self.play_options() };
        if let Some(message) = nothing_audible(&opts, Heard::Instruments) {
            self.view.error = Some(message);
            return;
        }
        self.playback.stop_audition();
        self.sync_control();
        let cue = playback::Cue { t: 0.0, sound: playback::Sound::Drum { lane, velocity: 100 } };
        let start = Instant::now() + Duration::from_millis(300);
        let player = Player::start(start, vec![cue], 0.01, opts, self.playback.audition_control().clone());
        self.playback.begin_audition(player);
    }

    pub(super) fn update_audition(&mut self) {
        let errors = self.playback.poll_audition();
        self.report_sound_errors(errors);
    }

    /// `completed`: the whole range was played (otherwise notes after the
    /// stop point are left ungraded).
    /// Stops the take, and shows how it went on the status line.
    pub(super) fn stop_take(&mut self, reason: StopReason) {
        match self.finish_take(reason) {
            TakeOutcome::NoTake => {}
            TakeOutcome::NothingDue => self.view.status = "Take stopped before any notes were due — nothing to grade.".into(),
            TakeOutcome::Graded { summary, clean_bpm } => {
                self.view.status = match clean_bpm {
                    Some(bpm) => format!("{summary} · {}", self.note_clean_rudiment(bpm)),
                    None => summary,
                };
            }
        }
        // Stopped by the player: the passes that are left are not recorded, and the ones that were are summed up.
        if reason == StopReason::Aborted {
            if let Some(line) = self.practice.run.take().and_then(|run| run.summary(true)) {
                self.view.status = line;
            }
        }
    }

    /// Stops the metronome and the take that records, grades the take and puts it in the history;
    /// says nothing, and returns what came of it.
    pub(super) fn finish_take(&mut self, reason: StopReason) -> TakeOutcome {
        if let Some(mut m) = self.take_clicks.take() {
            m.stop();
        }
        let Some(take) = self.practice.take.as_mut() else { return TakeOutcome::NoTake };
        if !take.finish(reason, &self.cfg.tol, Instant::now()) {
            return TakeOutcome::NoTake;
        }
        let take = &*take;
        let r = take.report();
        if r.evaluated == 0 {
            return TakeOutcome::NothingDue;
        }
        let number = take.number();
        let score = self.practice.score.as_ref();
        let bpm = score.map_or(0.0, |s| take.bpm(s));
        let range = if take.window() == Window::Adaptive {
            take.label().to_string()
        } else {
            score.map(|s| take.range_text(s)).unwrap_or_default()
        };
        let clean = reason == StopReason::Completed && take.window() == Window::Adaptive && r.overall >= CLEAN_TAKE;
        if let Some(run) = self.practice.run.as_mut() {
            run.record(r.overall);
        }
        let figures = format!(
            "{:.0} ({}) — accuracy {:.0}%, timing {:+.0} ± {:.0} ms, {} missed, {} extra",
            r.overall,
            r.letter(),
            r.accuracy * 100.0,
            r.mean_dt_ms,
            r.std_dt_ms,
            r.missed,
            r.extra
        );
        let o = match self.source {
            Source::Score => &self.cfg.score,
            Source::Rudiments => &self.cfg.rudiments,
        };
        let past = score.map(|s| PastTake {
            take: take.clone(),
            score: self.history.score_copy(s, self.score_gen),
            score_gen: self.score_gen,
            range,
            bpm,
            count_in_bars: o.count_in_bars,
            click: o.click,
            run: self.history.runs,
            multi: self.practice.run.as_ref().is_some_and(Run::is_multi),
        });
        if let Some(past) = past {
            self.history.push(past);
        }
        let summary = format!("{}: {figures}", self.take_name(number));
        TakeOutcome::Graded { summary, clean_bpm: clean.then_some(bpm) }
    }

    pub(super) fn update_take(&mut self) {
        let Some(take) = self.practice.take.as_mut() else { return };
        if take.update(&self.cfg.tol, Instant::now()) {
            let graded = self.practice.run.as_ref().map_or(0, Run::finished);
            self.stop_take(StopReason::Completed);
            self.go_on_with_the_run(graded);
        }
    }

    /// After a take that ran to its end: the next pass of the run, or the line that sums the run up.
    /// A take that could not be graded ends the run, so it cannot go on for ever.
    pub(super) fn go_on_with_the_run(&mut self, graded_before: usize) {
        let Some(run) = self.practice.run.as_ref() else { return };
        if run.finished() > graded_before && run.wants_more() {
            if self.opts().tap_n_go {
                if let Some(run) = self.practice.run.as_mut() {
                    run.wait(Instant::now());
                }
                return;
            }
            self.begin_take();
            if self.take_running() {
                return;
            }
        }
        if let Some(run) = self.practice.run.take() {
            if let Some(line) = run.summary(false) {
                self.view.status = line;
            }
        }
    }

    /// Whether a recording is going on: a take records, or its run waits for a hit (tap'n'go).
    pub(super) fn recording(&self) -> bool {
        self.take_running() || self.waiting_run().is_some()
    }

    /// The run that waits for a hit before its next pass.
    pub(super) fn waiting_run(&self) -> Option<&Run> {
        self.practice.run.as_ref().filter(|r| r.waiting_since().is_some())
    }

    /// A hit at `at` while a run waits starts its next pass. `true` when the hit was taken by the
    /// wait, also one so soon after the pass that it is its last stroke ringing on.
    pub(super) fn tap_to_go(&mut self, at: Instant) -> bool {
        let Some(since) = self.waiting_run().and_then(Run::waiting_since) else { return false };
        if at.saturating_duration_since(since) < TAP_GUARD {
            return true;
        }
        if let Some(run) = self.practice.run.as_mut() {
            run.go_on();
        }
        // Back to where it is played, if another tab was looked at meanwhile.
        self.show_tab(match self.source {
            Source::Score => Tab::Score,
            Source::Rudiments => Tab::Rudiments,
        });
        self.begin_take();
        if !self.take_running() {
            self.practice.run = None;
        }
        true
    }

    pub(super) fn start_calibration(&mut self) {
        self.stop_all_sound();
        self.ensure_audio();
        let beat = 0.6; // 100 BPM
        let zero = Instant::now() + Duration::from_secs_f64(1.0);
        let beats: Vec<f64> = (0..16).map(|i| i as f64 * beat).collect();
        let click_track: Vec<Click> = beats.iter().map(|t| Click { t: Seconds(*t), accent: false }).collect();
        let cues = playback::click_cues(&click_track);
        // Its own switches: the calibration clicks must sound whatever the click switch says.
        // The calibration measures the whole delay, so its MIDI click is not moved.
        let control = SoundSwitches::new();
        control.set_click_volume(self.opts().click_volume);
        let opts = self.calibration_options();
        let player = Player::start(zero, cues, beats.last().map_or(0.0, |last| last + beat), opts, control);
        self.calibration = Some(Calibration { zero, beats, hits: Vec::new(), clicks: player });
        self.view.status = "Calibrating: hit any pad together with the 16 clicks…".into();
    }

    pub(super) fn update_calibration(&mut self) {
        let Some(cal) = self.calibration.as_ref() else { return };
        let now = signed_secs(Instant::now(), cal.zero).0;
        if now < cal.beats.last().copied().unwrap_or(0.0) + 0.6 {
            return;
        }
        // Skip the first 4 clicks (getting into the groove).
        let mut offsets: Vec<f64> = cal.beats[4..]
            .iter()
            .filter_map(|b| cal.hits.iter().map(|h| h - b).filter(|d| d.abs() < 0.25).min_by(|x, y| x.abs().total_cmp(&y.abs())))
            .collect();
        self.calibration = None;
        if offsets.len() < 6 {
            self.view.status = "Calibration failed: not enough hits near the clicks. Is the metronome audible?".into();
            return;
        }
        offsets.sort_by(|a, b| a.total_cmp(b));
        let median = offsets[offsets.len() / 2] * 1000.0;
        self.cfg.latency_ms = median.round();
        self.cfg.latency_engine = crate::audio::ENGINE_GENERATION;
        self.view.status = format!("Latency calibrated: {:.0} ms ({} hits)", median, offsets.len());
    }

    /// What the take shows on the score: the notes played and the grades, as of the last hit or grading.
    pub(super) fn take_shown(&self) -> Option<Rc<Shown>> {
        Some(self.practice.take.as_ref()?.shown(self.practice.score.as_ref()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn options(playback_midi: bool, click_midi: bool) -> PlayOptions {
        let cfg = Config { playback_audio: false, click_audio: false, playback_midi, click_midi, ..Config::default() };
        DrumApp::with_config(cfg).play_options()
    }

    #[test]
    fn what_cannot_be_heard_is_told_in_one_place_for_the_music_the_click_and_the_instruments() {
        let nothing = options(false, false);
        for what in [Heard::Playback, Heard::Click, Heard::Instruments] {
            let message = nothing_audible(&nothing, what).expect("nothing is switched on");
            assert!(message.contains("Sound page of Settings"), "{message}");
        }
        let click_only = options(false, true);
        assert!(nothing_audible(&click_only, Heard::Playback).is_none(), "the click is heard with the music");
        assert!(nothing_audible(&click_only, Heard::Click).is_none());
        assert!(nothing_audible(&click_only, Heard::Instruments).is_some(), "but no instrument sounds");
        let drums_only = options(true, false);
        assert!(nothing_audible(&drums_only, Heard::Playback).is_none() && nothing_audible(&drums_only, Heard::Instruments).is_none());
        assert!(nothing_audible(&drums_only, Heard::Click).is_some());
    }

    #[test]
    fn the_midi_clock_follows_the_settings_and_opens_the_midi_output_by_itself() {
        use crate::config::ClockStart;
        let off = DrumApp::with_config(Config { playback_midi: false, click_midi: false, ..Config::default() });
        assert!(off.play_options().clock.is_none() && off.play_options().midi_port.is_none());
        let cfg = Config {
            midi_clock: true,
            midi_clock_start: ClockStart::Downbeat,
            midi_clock_position: true,
            playback_audio: false,
            click_audio: false,
            playback_midi: false,
            click_midi: false,
            midi_out_port: "V31".into(),
            ..Config::default()
        };
        let app = DrumApp::with_config(cfg);
        let opts = app.play_options();
        assert_eq!(opts.clock, Some(ClockOptions { start: ClockStart::Downbeat, position: true }));
        assert_eq!(opts.midi_port.as_deref(), Some("V31"), "the output is opened for the clock alone");
        assert!(nothing_audible(&opts, Heard::Playback).is_none() && nothing_audible(&opts, Heard::Click).is_none());
        assert!(nothing_audible(&opts, Heard::Instruments).is_some(), "an instrument is not made heard by a clock");
    }

    fn silent_app() -> DrumApp {
        DrumApp::with_config(Config { click_audio: false, click_midi: false, ..Config::default() })
    }

    #[test]
    fn a_calibration_plays_sixteen_clicks_on_its_own_and_ends_with_the_median_offset() {
        let mut app = silent_app();
        app.start_calibration();
        let cal = app.calibration.as_mut().expect("it began");
        assert_eq!(cal.beats.len(), 16);
        // It is long over, and every hit came 45 ms after its click (and a stray one far from any).
        cal.zero = Instant::now() - Duration::from_secs(30);
        cal.hits = cal.beats.iter().map(|b| b + 0.045).chain([0.31]).collect();
        app.update_calibration();
        assert!(app.calibration.is_none(), "it is over, and its clicks stopped with it");
        assert_eq!(app.cfg.latency_ms, 45.0);
        assert!(app.view.status.contains("45 ms"), "{}", app.view.status);
    }

    #[test]
    fn a_calibration_without_enough_hits_fails_and_says_so() {
        let mut app = silent_app();
        app.start_calibration();
        let cal = app.calibration.as_mut().unwrap();
        cal.zero = Instant::now() - Duration::from_secs(30);
        cal.hits = vec![cal.beats[5] + 0.01];
        let before = app.cfg.latency_ms;
        app.update_calibration();
        assert!(app.view.status.starts_with("Calibration failed"), "{}", app.view.status);
        assert_eq!(app.cfg.latency_ms, before);
    }

    #[test]
    fn anything_that_starts_sound_ends_a_calibration() {
        let mut app = silent_app();
        app.start_calibration();
        assert!(app.calibration.is_some());
        app.stop_all_sound();
        assert!(app.calibration.is_none());
    }

    fn app_with_clock() -> DrumApp {
        use crate::config::ClockStart;
        let cfg = Config {
            midi_clock: true,
            midi_clock_start: ClockStart::CountIn,
            click_audio: false,
            click_midi: false,
            midi_out_port: "V31".into(),
            ..Config::default()
        };
        let mut app = DrumApp::with_config(cfg);
        app.open_file(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("basic_rock_beat.musicxml"));
        app
    }

    #[test]
    fn the_clicks_of_a_take_carry_the_clock_and_open_the_midi_output_for_it() {
        let app = app_with_clock();
        let opts = app.click_run_options("take");
        assert!(opts.clock.is_some());
        assert_eq!(opts.midi_port.as_deref(), Some("V31"), "the clock alone opens the output");
        assert!(!opts.click_midi && !opts.audio && !opts.midi_drums, "and nothing else is sent");
        let off = DrumApp::with_config(Config { click_audio: false, click_midi: false, ..Config::default() });
        assert!(off.click_run_options("take").clock.is_none() && off.click_run_options("take").midi_port.is_none());
    }

    #[test]
    fn a_calibration_sends_no_clock_and_does_not_move_its_click() {
        let app = DrumApp::with_config(Config { midi_clock: true, click_midi: false, click_audio: false, ..Config::default() });
        let opts = app.calibration_options();
        assert!(opts.clock.is_none() && opts.midi_port.is_none(), "the clock does not open the output for a calibration");
        assert_eq!(opts.midi_delay, Duration::ZERO);
        let with_click = DrumApp::with_config(Config { click_midi: true, midi_out_port: "V31".into(), ..Config::default() });
        assert_eq!(with_click.calibration_options().midi_port.as_deref(), Some("V31"));
    }

    #[test]
    fn the_clock_of_a_take_starts_with_the_count_in_and_has_a_tick_for_every_24th_of_a_quarter() {
        let app = app_with_clock();
        let plan = app.plan_run(true).expect("a score is loaded");
        let score = app.practice.score.as_ref().unwrap();
        let clock = plan_clock(score, &plan, &app.clock_options().unwrap());
        let ticks = clock.iter().filter(|c| c.sound == playback::Sound::Clock(playback::ClockMsg::Tick)).count();
        let first = &score.measures()[plan.from];
        let quarters = (score.measures()[plan.to].end_q() - first.start_q).0 + first.beat_q().0 * plan.count_in_beats as f64;
        assert_eq!(ticks, (quarters * 24.0).round() as usize, "the count-in is clocked too");
        let start = clock.iter().find(|c| c.sound == playback::Sound::Clock(playback::ClockMsg::Start)).expect("a Start");
        assert!(start.t < 0.0, "Start is with the count-in, before the first beat: {}", start.t);
        // The same run as a take: its cues are the clicks and the clock, in order of time.
        let cues = playback::with_clock(playback::click_cues(&plan.clicks), clock);
        assert!(cues.windows(2).all(|w| w[0].t <= w[1].t));
    }

    #[test]
    fn with_the_start_at_the_first_beat_a_take_sends_nothing_during_the_count_in() {
        use crate::config::ClockStart;
        let mut app = app_with_clock();
        app.cfg.midi_clock_start = ClockStart::Downbeat;
        let plan = app.plan_run(true).expect("a score is loaded");
        assert!(plan.count_in_beats > 0, "there is a count-in");
        let score = app.practice.score.as_ref().unwrap();
        let clock = plan_clock(score, &plan, &app.clock_options().unwrap());
        assert!(clock.iter().all(|c| c.t >= -0.01), "nothing before the first beat but the Start a moment ahead of it");
        let start = clock.iter().find(|c| c.sound == playback::Sound::Clock(playback::ClockMsg::Start)).expect("a Start");
        assert!(start.t < 0.0 && start.t > -0.01, "{}", start.t);
    }
}
