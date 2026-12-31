use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::config::MAX_LANE_GAIN;
use crate::controller::{Action, Command};
use crate::drums::Lane;
use crate::rudiments::{Lead, MAX_REPEATS};

use super::super::{DrumApp, Source, Tab};
use super::*;

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("basic_rock_beat.musicxml")
}

fn app_with_score() -> DrumApp {
    let mut app = DrumApp::with_config(Config::default());
    app.open_file(&sample());
    assert!(app.practice.score.is_some());
    app
}

#[test]
fn a_controller_is_noticed_when_plugged_in_or_pulled_out() {
    let ports = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let both = ports(&["Roland V31", "X-TOUCH MINI"]);
    assert_eq!(watch_step(None, &both, "X-TOUCH", Some("Roland V31")), Watch::Connect);
    assert_eq!(watch_step(Some("X-TOUCH MINI"), &both, "X-TOUCH", Some("Roland V31")), Watch::Keep);
    let only_drums = ports(&["Roland V31"]);
    assert_eq!(watch_step(Some("X-TOUCH MINI"), &only_drums, "X-TOUCH", Some("Roland V31")), Watch::Lost);
    assert_eq!(watch_step(None, &only_drums, "X-TOUCH", Some("Roland V31")), Watch::Keep, "still waiting");
    // The drum input is never mistaken for the controller.
    assert_eq!(watch_step(None, &only_drums, "Roland", Some("Roland V31")), Watch::Keep);
    assert_eq!(watch_step(None, &only_drums, "Roland", None), Watch::Connect);
}

#[test]
fn the_tempo_encoder_and_fader_change_the_practice_tempo() {
    let mut app = app_with_score();
    app.apply_command(Command::Turn(Action::Tempo, 5));
    assert_eq!(app.practice.tempo.value(), 105.0);
    app.apply_command(Command::Turn(Action::Tempo, -500));
    assert_eq!(app.practice.tempo.value(), 25.0, "clamped");
    app.apply_command(Command::Set(Action::Tempo, 1.0));
    assert_eq!(app.practice.tempo.value(), 150.0);
    app.apply_command(Command::Press(Action::TempoReset));
    assert_eq!(app.practice.tempo.value(), 100.0);
    app.apply_command(Command::Press(Action::TempoDown));
    assert_eq!(app.practice.tempo.value(), 95.0);
    assert_eq!(app.controller_state().tempo, (95.0 - 25.0) / 125.0);
}

#[test]
fn on_the_metronome_tab_the_tempo_controls_set_its_bpm() {
    let mut app = app_with_score();
    app.view.tab = Tab::Metronome;
    app.apply_command(Command::Turn(Action::Tempo, 10));
    assert_eq!(app.cfg.metro_bpm, 110.0);
    assert_eq!(app.practice.tempo.value(), 100.0, "the practice tempo is left alone");
    app.apply_command(Command::Set(Action::Tempo, 0.0));
    assert_eq!(app.cfg.metro_bpm, 20.0);
    // Without a score the metronome is the only tempo there is.
    let mut bare = DrumApp::with_config(Config::default());
    bare.apply_command(Command::Turn(Action::Tempo, -10));
    assert_eq!(bare.cfg.metro_bpm, 90.0);
}

#[test]
fn the_tap_key_taps_the_metronome_tempo_on_its_tab() {
    let mut app = app_with_score();
    app.view.tab = Tab::Metronome;
    app.press(Action::TapTempo);
    assert_eq!(app.view.status, "Tap the tempo…", "one tap is not a tempo yet");
    assert_eq!(app.cfg.metro_bpm, 100.0);
}

#[test]
fn range_encoders_keep_the_range_valid() {
    let mut app = app_with_score();
    let last = app.practice.score.as_ref().unwrap().measures().len() - 1;
    assert_eq!((app.practice.range_from, app.practice.range_to), (0, last));
    app.apply_command(Command::Turn(Action::RangeFrom, 2));
    assert_eq!(app.practice.range_from, 2.min(last));
    app.apply_command(Command::Turn(Action::RangeFrom, 100));
    assert_eq!(app.practice.range_from, last, "not past the end");
    app.apply_command(Command::Turn(Action::RangeTo, -100));
    assert_eq!(app.practice.range_to, app.practice.range_from, "the end never goes before the start");
    app.apply_command(Command::Set(Action::RangeFrom, 0.0));
    assert_eq!(app.practice.range_from, 0);
    app.apply_command(Command::Set(Action::RangeTo, 0.5));
    assert!(app.practice.range_to >= app.practice.range_from && app.practice.range_to <= last);
    app.practice.range_from = 0;
    app.practice.range_to = 1;
    app.apply_command(Command::Press(Action::RangeForward));
    assert_eq!((app.practice.range_from, app.practice.range_to), (2, 3.min(last)));
    app.apply_command(Command::Press(Action::RangeBack));
    assert_eq!((app.practice.range_from, app.practice.range_to), (0, 1));
}

#[test]
fn mixer_strips_control_groups_of_instruments() {
    let mut app = DrumApp::with_config(Config::default());
    app.apply_command(Command::Turn(Action::Gain(1), -4));
    for lane in [Lane::Snare, Lane::CrossStick] {
        assert!((app.cfg.gain_of(lane) - 0.8).abs() < 1e-5, "{lane:?}");
    }
    assert_eq!(app.cfg.gain_of(Lane::Kick), 1.0);
    assert!((app.controller_state().gain[1] - 0.8 / MAX_LANE_GAIN).abs() < 1e-5);
    app.apply_command(Command::Turn(Action::Gain(1), 4));
    assert!(app.cfg.lane_gain.is_empty(), "back at the default, nothing is stored");
    app.apply_command(Command::Set(Action::Gain(0), 1.0));
    assert_eq!(app.cfg.gain_of(Lane::Kick), MAX_LANE_GAIN);

    app.apply_command(Command::Press(Action::Mute(2)));
    for lane in [Lane::HiHatClosed, Lane::HiHatOpen, Lane::HiHatPedal] {
        assert!(app.cfg.lane_mute.contains(&lane), "{lane:?}");
    }
    assert!(app.controller_state().mute[2]);
    app.apply_command(Command::Press(Action::Mute(2)));
    assert!(app.cfg.lane_mute.is_empty());

    app.apply_command(Command::Press(Action::Solo(7)));
    assert!(app.playback.is_soloed(Lane::Ride) && app.controller_state().solo[7]);
    assert_eq!(app.cfg.effective_gain(app.playback.solo(), Lane::Kick), 0.0);
    app.apply_command(Command::Press(Action::Solo(7)));
    assert!(app.playback.solo().is_empty());
}

#[test]
fn volume_encoders_move_in_small_steps_within_range() {
    let mut app = DrumApp::with_config(Config::default());
    app.cfg.score.click_volume = 0.5;
    app.apply_command(Command::Turn(Action::ClickVolume, 3));
    assert_eq!(app.cfg.score.click_volume, 0.56);
    app.apply_command(Command::Turn(Action::ClickVolume, 1000));
    assert_eq!(app.cfg.score.click_volume, 1.0);
    app.apply_command(Command::Set(Action::MusicVolume, 0.25));
    assert_eq!(app.cfg.playback_volume, 0.25);
    app.cfg.score.count_in_bars = 0;
    app.apply_command(Command::Turn(Action::CountIn, 5));
    assert_eq!(app.cfg.score.count_in_bars, 1, "one step at a time");
    app.apply_command(Command::Turn(Action::CountIn, 50));
    app.apply_command(Command::Turn(Action::CountIn, 50));
    assert_eq!(app.cfg.score.count_in_bars, 2);
    app.apply_command(Command::Turn(Action::BarsPerRow, 1));
    assert_eq!(app.cfg.score.bars_per_row, 1);
    app.apply_command(Command::Set(Action::BarsPerRow, 1.0));
    assert_eq!(app.cfg.score.bars_per_row, 8);
}

#[test]
fn switches_and_tabs() {
    let mut app = app_with_score();
    let click = app.cfg.score.click;
    app.apply_command(Command::Press(Action::Click));
    assert_eq!(app.cfg.score.click, !click);
    assert!(app.practice.notes && !app.cfg.score.passes.is_repeating());
    app.apply_command(Command::Press(Action::Loop));
    app.apply_command(Command::Press(Action::Notes));
    assert!(!app.practice.notes && app.cfg.score.passes.is_repeating());
    let s = app.controller_state();
    assert!(s.looping && !s.notes && !s.record && !s.listen && !s.metronome);

    assert!(app.view.tab == Tab::Score);
    for expected in [Tab::Rudiments, Tab::Metronome, Tab::Results, Tab::Settings, Tab::Score] {
        app.apply_command(Command::Press(Action::NextTab));
        assert!(app.view.tab == expected);
    }
    let mut bare = DrumApp::with_config(Config::default());
    bare.apply_command(Command::Press(Action::NextTab));
    assert!(bare.view.tab == Tab::Rudiments, "no Score tab without a score");
}

#[test]
fn with_a_rudiment_the_range_controls_choose_repetitions_lead_and_rudiment() {
    let mut app = app_with_score();
    app.apply_command(Command::Press(Action::NextTab));
    assert!(app.view.tab == Tab::Rudiments && app.source == Source::Rudiments);
    assert_eq!(app.cfg.rudiment, 1);

    // The encoder that browses the recent scores browses the rudiments, one at a time.
    app.apply_command(Command::Turn(Action::BrowseScores, 1));
    assert_eq!(app.cfg.rudiment, 2);
    app.apply_command(Command::Turn(Action::BrowseScores, 50));
    assert_eq!(app.cfg.rudiment, 3);
    app.apply_command(Command::Press(Action::RangeForward));
    assert_eq!(app.cfg.rudiment, 4);
    app.apply_command(Command::Press(Action::RangeBack));
    app.apply_command(Command::Press(Action::RangeBack));
    assert_eq!(app.cfg.rudiment, 2);
    assert_eq!(app.practice.score.as_ref().unwrap().title, "Single stroke four", "the score follows at once");

    // First and last measure become the repetitions and the lead; the rings show them.
    let repeats = app.cfg.rudiment_repeats;
    app.apply_command(Command::Turn(Action::RangeFrom, 3));
    assert_eq!(app.cfg.rudiment_repeats, repeats + 3);
    assert_eq!(app.practice.score.as_ref().unwrap().measures().len(), repeats + 3);
    app.apply_command(Command::Turn(Action::RangeTo, 1));
    assert_eq!(app.rudiment_lead(), Lead::Left);
    app.apply_command(Command::Turn(Action::RangeTo, -1));
    assert_eq!(app.rudiment_lead(), Lead::Right);
    app.apply_command(Command::Turn(Action::RangeTo, -1));
    assert_eq!(app.rudiment_lead(), Lead::Alternate, "the choice goes round");
    let s = app.controller_state();
    assert!((s.range_from - (repeats + 2) as f32 / (MAX_REPEATS - 1) as f32).abs() < 1e-6);
    assert_eq!(s.range_to, 1.0);
    app.apply_command(Command::Set(Action::RangeFrom, 0.0));
    assert_eq!(app.cfg.rudiment_repeats, 1);
    app.apply_command(Command::Set(Action::Repeats, 1.0));
    assert_eq!(app.cfg.rudiment_repeats, MAX_REPEATS);

    // The tempo is in BPM, within its own range, and resets to the rudiment's starting tempo.
    assert_eq!(app.practice.tempo.value(), 60.0);
    app.apply_command(Command::Turn(Action::Tempo, 5));
    assert_eq!(app.practice.tempo.value(), 65.0);
    app.apply_command(Command::Set(Action::Tempo, 1.0));
    assert_eq!(app.practice.tempo.value(), crate::practice_tempo::BPM_RANGE.1);
    app.apply_command(Command::Set(Action::Tempo, 0.0));
    assert_eq!(app.practice.tempo.value(), crate::practice_tempo::BPM_RANGE.0);
    app.apply_command(Command::Press(Action::TempoReset));
    assert_eq!(app.practice.tempo.value(), 60.0);
    assert!((app.controller_state().tempo - (60.0 - 30.0) / (240.0 - 30.0)).abs() < 1e-6);

    // Back on the Score tab the same controls are about the measures again.
    app.apply_command(Command::Press(Action::NextTab));
    app.apply_command(Command::Press(Action::NextTab));
    app.apply_command(Command::Press(Action::NextTab));
    app.apply_command(Command::Press(Action::NextTab));
    assert!(app.view.tab == Tab::Score && app.source == Source::Score);
    let (from, to) = (app.practice.range_from, app.practice.range_to);
    app.apply_command(Command::Turn(Action::RangeTo, -1));
    assert_eq!((app.practice.range_from, app.practice.range_to), (from, to - 1));
    assert_eq!(app.cfg.rudiment_repeats, MAX_REPEATS, "the rudiment is left alone");
}

#[test]
fn the_rudiment_controls_are_locked_while_a_take_records() {
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    app.apply_command(Command::Press(Action::NextTab));
    app.apply_command(Command::Press(Action::Record));
    assert!(app.take_running());
    app.apply_command(Command::Press(Action::NextRudiment));
    app.apply_command(Command::Turn(Action::Repeats, 3));
    app.apply_command(Command::Turn(Action::Lead, 1));
    assert_eq!(app.cfg.rudiment, 1);
    assert_eq!(app.cfg.rudiment_repeats, crate::rudiments::DEFAULT_REPEATS);
    assert!(app.rud.lead.is_none());
    assert!(app.view.status.contains("Locked"), "{}", app.view.status);
    app.apply_command(Command::Press(Action::Stop));
    app.apply_command(Command::Press(Action::NextRudiment));
    assert_eq!(app.cfg.rudiment, 2);
}

/// A key press as the window would deliver it, handled by the keyboard shortcuts.
fn press_key(app: &mut DrumApp, key: egui::Key) {
    let ctx = egui::Context::default();
    let mut input = egui::RawInput::default();
    input.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
    let _ = ctx.run(input, |ctx| app.shortcut_keys(ctx));
}

#[test]
fn the_keys_and_the_controller_buttons_follow_the_same_rules() {
    // Without a score both say so.
    let mut app = DrumApp::with_config(Config::default());
    press_key(&mut app, egui::Key::R);
    assert_eq!(app.view.status, "Open a score first.");
    app.view.status.clear();
    app.apply_command(Command::Press(Action::Record));
    assert_eq!(app.view.status, "Open a score first.");

    // With one, R records and a second R stops, as the Record button does.
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    press_key(&mut app, egui::Key::R);
    assert!(app.take_running());
    // The modes cannot be changed while the take records, by key or by button.
    let passes = app.cfg.score.passes;
    press_key(&mut app, egui::Key::M);
    app.apply_command(Command::Press(Action::Loop));
    assert!(!app.metro_run.is_running() && app.cfg.score.passes == passes);
    assert!(app.take_running());
    press_key(&mut app, egui::Key::R);
    assert!(!app.take_running(), "R stops the recording like the Record button");

    // Esc stops whatever runs, and K switches the click, as the buttons do.
    press_key(&mut app, egui::Key::R);
    assert!(app.take_running());
    press_key(&mut app, egui::Key::Escape);
    assert!(!app.take_running());
    let click = app.cfg.score.click;
    press_key(&mut app, egui::Key::K);
    assert_eq!(app.cfg.score.click, !click);
}

#[test]
fn a_locked_change_says_so_once_and_changes_nothing() {
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    app.apply_command(Command::Press(Action::Record));
    assert!(app.take_running());
    let tempo = app.practice.tempo;
    app.view.status.clear();
    app.apply_command(Command::Turn(Action::Tempo, 5));
    app.apply_command(Command::Set(Action::RangeTo, 0.5));
    app.apply_command(Command::Press(Action::TempoUp));
    assert_eq!(app.practice.tempo, tempo);
    assert_eq!(app.view.status, "Locked while a take is recording.");
    // What is not a change of tempo, range or score is not locked.
    let volume = app.cfg.score.click_volume;
    app.apply_command(Command::Turn(Action::ClickVolume, -5));
    assert!(app.cfg.score.click_volume < volume, "the volume still moves");
}

#[test]
fn recent_scores_are_browsed_and_opened() {
    let mut app = DrumApp::with_config(Config::default());
    app.apply_command(Command::Turn(Action::BrowseScores, 1));
    assert!(app.view.status.contains("no recent"));
    let sample = sample().to_string_lossy().into_owned();
    app.cfg.recent_files = vec!["missing-1.musicxml".into(), sample, "missing-2.musicxml".into()];
    app.apply_command(Command::Turn(Action::BrowseScores, 1));
    assert_eq!(app.controller.cursor, 1);
    assert!(app.view.status.contains("basic_rock_beat") && app.view.status.contains("2/3"), "{}", app.view.status);
    app.apply_command(Command::Turn(Action::BrowseScores, 50));
    assert_eq!(app.controller.cursor, 2);
    app.apply_command(Command::Turn(Action::BrowseScores, -50));
    assert_eq!(app.controller.cursor, 0);
    app.apply_command(Command::Turn(Action::BrowseScores, 1));
    app.apply_command(Command::Press(Action::OpenScore));
    assert!(app.practice.score.is_some() && app.view.tab == Tab::Score);
}

#[test]
fn loop_worst_bar_and_discard_need_a_take() {
    let mut app = app_with_score();
    app.apply_command(Command::Press(Action::LoopWorstBar));
    assert_eq!(app.view.status, "Record a take first.");
    assert!(!app.cfg.score.passes.is_repeating());
    app.apply_command(Command::Press(Action::DiscardTake));
    let mut closed = DrumApp::with_config(Config::default());
    closed.apply_command(Command::Press(Action::Record));
    assert_eq!(closed.view.status, "Open a score first.");
    assert!(closed.practice.take.is_none() && !closed.playback.is_listening());
}

#[test]
fn the_controller_page_draws_with_and_without_a_controller() {
    let mut app = DrumApp::with_config(Config::default());
    app.refresh_controllers();
    // The built-in presets come first; the user's own (a folder this test does not control) follow.
    assert_eq!(
        app.controller.presets[..6],
        [
            "Behringer X-Touch Mini",
            "Behringer X-Touch Compact",
            "Novation Launch Control XL",
            "Korg nanoKONTROL2",
            "Akai MPK Mini",
            "Arturia BeatStep"
        ]
    );
    assert_eq!(app.controller.kinds["Behringer X-Touch Mini"], controller::PresetKind::Mackie);
    assert_eq!(app.controller.kinds["Korg nanoKONTROL2"], controller::PresetKind::Midi);
    let ctx = egui::Context::default();
    for message in ["", "No controller selected."] {
        app.controller.message = message.into();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| app.settings_controller(ui));
        });
    }
    // Choosing a preset whose device is not there says so instead of failing.
    app.cfg.controller_preset = "Behringer X-Touch Mini".into();
    app.cfg.controller_port = "no such port".into();
    app.connect_controller();
    // "not found", or on a machine without MIDI (CI) that MIDI could not be started: either way, no connection.
    assert!(app.controller.link.is_none() && app.controller.message.contains("Switch the controller"), "{}", app.controller.message);
    app.cfg.controller_preset = "No such preset".into();
    app.connect_controller();
    assert!(app.controller.message.contains("not found"));
}

#[test]
fn a_run_has_a_count_in_only_when_asked_for() {
    let mut app = app_with_score();
    app.cfg.score.count_in_bars = 1;
    let beats = app.practice.score.as_ref().unwrap().measures()[0].beats;
    assert_eq!(app.plan_run(true).unwrap().count_in_beats, beats);
    assert_eq!(app.plan_run(false).unwrap().count_in_beats, 0, "this is what Listen asks for when its count-in is off");
    assert!(app.cfg.score.listen_count_in, "Listen has one by default");
}

#[test]
fn the_passes_are_stepped_and_set_by_the_controller_and_follow_the_recording_lock() {
    use crate::config::Passes;
    let mut app = app_with_score();
    assert_eq!(app.cfg.score.passes, Passes::ONCE);
    app.apply_command(Command::Turn(Action::Passes, 2));
    assert_eq!(app.cfg.score.passes, Passes::Count(3));
    assert_eq!(app.view.status, "3 passes");
    app.apply_command(Command::Turn(Action::Passes, -10));
    assert_eq!(app.cfg.score.passes, Passes::ONCE, "it stops at one");
    app.apply_command(Command::Set(Action::Passes, 1.0));
    assert_eq!(app.cfg.score.passes, Passes::Unlimited, "the top of a fader is unlimited");
    assert_eq!(app.view.status, "unlimited passes");
    assert_eq!(app.controller_state().level(Action::Passes), Some(1.0));
    app.apply_command(Command::Set(Action::Passes, 0.0));
    assert_eq!(app.cfg.score.passes, Passes::ONCE);
    assert_eq!(app.controller_state().level(Action::Passes), Some(0.0));
    app.apply_command(Command::Turn(Action::Passes, 1));
    assert_eq!(app.controller_state().level(Action::Passes), Some(1.0 / Passes::MAX as f32));
    // The loop button goes between one pass and unlimited (from more than one, it goes back to one).
    app.cfg.score.passes = Passes::ONCE;
    app.apply_command(Command::Press(Action::Loop));
    assert_eq!(app.cfg.score.passes, Passes::Unlimited);
    app.apply_command(Command::Press(Action::Loop));
    assert_eq!(app.cfg.score.passes, Passes::ONCE);
    // A recording locks the count like the other settings of the run.
    app.cfg.click_midi = false;
    press_key(&mut app, egui::Key::R);
    assert!(app.take_running());
    app.apply_command(Command::Turn(Action::Passes, 3));
    app.apply_command(Command::Set(Action::Passes, 1.0));
    assert_eq!(app.cfg.score.passes, Passes::ONCE);
}

#[test]
fn a_take_has_its_clicks_on_a_player_of_its_own_that_goes_once_whatever_the_passes_are() {
    use crate::config::Passes;
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    app.cfg.score.passes = Passes::Count(3);
    app.cfg.score.click = true;
    press_key(&mut app, egui::Key::R);
    assert!(app.take_running());
    assert!(app.take_clicks.is_some(), "the count-in and clicks are being played");
    let control = app.playback.take_control();
    assert_eq!(control.passes(), Passes::ONCE, "the take is one pass: the passes of Listen are not its own");
    assert!(control.click());
    // The click switch follows the setting, while the take records.
    press_key(&mut app, egui::Key::K);
    assert!(!app.cfg.score.click);
    app.sync_control();
    assert!(!app.playback.take_control().click());
    press_key(&mut app, egui::Key::Escape);
    assert!(!app.take_running());
    assert!(app.take_clicks.is_none(), "the clicks stop with the take");
}

/// Ends the take that records as if it ran to its end, and lets the run go on.
fn finish_pass(app: &mut DrumApp) {
    let graded = app.practice.run.as_ref().map_or(0, |r| r.finished());
    app.stop_take(crate::app::take::StopReason::Completed);
    app.go_on_with_the_run(graded);
}

#[test]
fn a_recording_of_three_passes_is_three_takes_one_after_the_other_and_one_line_at_the_end() {
    use crate::config::Passes;
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    app.cfg.score.passes = Passes::Count(3);
    press_key(&mut app, egui::Key::R);
    assert!(app.take_running() && app.view.status.contains("pass 1 of 3"), "{}", app.view.status);
    finish_pass(&mut app);
    assert!(app.take_running(), "the second pass begins by itself");
    assert_eq!(app.practice.take.as_ref().unwrap().number(), 2);
    assert!(app.view.status.contains("pass 2 of 3"), "{}", app.view.status);
    finish_pass(&mut app);
    assert!(app.take_running() && app.practice.take.as_ref().unwrap().number() == 3);
    finish_pass(&mut app);
    assert!(!app.take_running() && app.take_clicks.is_none(), "after the third it is over");
    assert!(app.view.status.starts_with("3 passes recorded"), "{}", app.view.status);
    assert_eq!(app.history.takes.len(), 3, "each pass is a take of its own");
    assert!(app.practice.run.is_none());
}

#[test]
fn stopping_a_recording_of_several_passes_ends_the_run_and_says_how_far_it_got() {
    use crate::config::Passes;
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    app.cfg.score.passes = Passes::Count(4);
    press_key(&mut app, egui::Key::R);
    finish_pass(&mut app);
    finish_pass(&mut app);
    press_key(&mut app, egui::Key::Escape);
    assert!(!app.take_running() && app.practice.run.is_none());
    assert!(app.view.status.starts_with("Stopped after 2 of 4 passes"), "{}", app.view.status);
    // A fresh recording starts a new run.
    press_key(&mut app, egui::Key::R);
    assert!(app.view.status.contains("pass 1 of 4"), "{}", app.view.status);
}

#[test]
fn one_pass_records_one_take_as_before() {
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    press_key(&mut app, egui::Key::R);
    assert!(!app.view.status.contains("pass"), "{}", app.view.status);
    finish_pass(&mut app);
    assert!(!app.take_running());
    assert!(app.view.status.starts_with("Recording 1:"), "{}", app.view.status);
}

#[test]
fn the_report_of_a_take_names_the_build_the_take_the_sound_and_the_grading() {
    let mut app = app_with_score();
    assert!(app.take_report().is_none(), "no take, no report");
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    app.cfg.latency_ms = 45.0;
    press_key(&mut app, egui::Key::R);
    assert!(app.take_running());
    press_key(&mut app, egui::Key::Escape);
    let text = app.take_report().expect("a take was made");
    for want in [
        "== Program\nVersion: ",
        "Build: ",
        "Written (UTC): 20",
        "== Take\nTake: Recording 1",
        "Tempo: ",
        "== Sound\nAudio output: ",
        "Latency compensation: 45 ms",
        "MIDI clock: off",
        "== Grading\nPerfect within: ",
        "== Result",
        "== Every note",
    ] {
        assert!(text.contains(want), "missing {want:?} in\n{text}");
    }
}

#[test]
fn the_results_tab_draws_a_graded_take_with_its_buttons_under_the_rating() {
    use crate::app::take::StopReason;
    let mut app = app_with_score();
    app.cfg.click_audio = false;
    app.cfg.click_midi = false;
    press_key(&mut app, egui::Key::R);
    let tol = app.cfg.tol;
    let take = app.practice.take.as_mut().expect("a take began");
    assert!(take.finish(StopReason::Completed, &tol, std::time::Instant::now()));
    assert!(take.report().evaluated > 0, "every note of a take that ended is graded, a missed one too");
    let ctx = egui::Context::default();
    for _ in 0..2 {
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| app.results_tab(ui));
        });
    }
    assert!(app.take_report().is_some());
}

#[test]
fn the_click_controls_change_the_settings_of_the_tab_that_is_open() {
    let mut app = DrumApp::with_config(Config::default());
    app.show_tab(Tab::Rudiments);
    app.press(Action::Click);
    app.turn(Action::CountIn, 1);
    assert!(!app.cfg.rudiments.click && app.cfg.score.click, "the rudiment's click, not the score's");
    assert_eq!((app.cfg.rudiments.count_in_bars, app.cfg.score.count_in_bars), (2, 1));
    app.show_tab(Tab::Metronome);
    app.set(Action::ClickVolume, 1.0);
    assert_eq!(app.cfg.metro_volume, 1.0);
    assert_eq!((app.cfg.score.click_volume, app.cfg.rudiments.click_volume), (0.5, 0.5), "the metronome has its own volume");
}

#[test]
fn with_tap_n_go_the_recording_waits_after_a_pass_for_a_hit_or_a_stop() {
    use crate::config::Passes;
    let mut app = app_with_score();
    app.cfg.score.passes = Passes::Count(3);
    app.cfg.score.tap_n_go = true;
    app.press(Action::Record);
    finish_pass(&mut app);
    assert!(!app.take_running() && app.recording(), "it waits");
    assert!(!app.unlocked(), "tempo and range stay locked");
    let now = std::time::Instant::now();
    assert!(app.tap_to_go(now), "the last stroke ringing on is swallowed");
    assert!(!app.take_running());
    app.handle_event(crate::midi::RawEvent {
        at: now + std::time::Duration::from_secs(2),
        note: 38,
        velocity: 90,
        channel: 10,
        hihat: None,
    });
    assert!(app.take_running(), "a hit starts the next pass");
    assert!(app.practice.take.as_ref().unwrap().hits().is_empty(), "and is not a note of it");
    finish_pass(&mut app);
    app.press(Action::Record);
    assert!(!app.recording() && app.practice.run.is_none(), "the Record button stops while it waits");
    assert!(app.view.status.starts_with("Stopped after 2 of 3 passes"), "{}", app.view.status);
}
