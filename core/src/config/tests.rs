use super::*;
use crate::practice_tempo::BPM_RANGE;

#[test]
fn settings_of_the_old_name_are_copied_to_the_new_folder_once() {
    let guard = crate::testing::TempDir::new("migrate");
    let base = guard.path().to_path_buf();
    let (old, new) = (base.join("DrumTutor"), base.join("RollModel"));
    std::fs::create_dir_all(old.join("sounds")).unwrap();
    std::fs::write(old.join("config.txt"), "latency_ms = 7\nrecent = a.musicxml\n").unwrap();
    std::fs::write(old.join("sounds").join("Kick.wav"), b"wav").unwrap();

    Config::migrate(&old, &new).unwrap();
    let c = Config::from_text(&std::fs::read_to_string(new.join("config.txt")).unwrap());
    assert_eq!(c.latency_ms, 7.0);
    assert_eq!(c.recent_files, ["a.musicxml"]);
    assert!(new.join("sounds").join("Kick.wav").is_file());
    assert!(old.join("config.txt").is_file(), "the old folder is left alone");

    // Settings changed under the new name are never overwritten by the old ones.
    std::fs::write(new.join("config.txt"), "latency_ms = 9\n").unwrap();
    Config::migrate(&old, &new).unwrap();
    assert_eq!(std::fs::read_to_string(new.join("config.txt")).unwrap(), "latency_ms = 9\n");
    // Nothing to migrate is not an error.
    Config::migrate(&base.join("missing"), &base.join("other")).unwrap();
    assert!(!base.join("other").exists());
}

#[test]
fn every_key_is_written_once_and_read_back() {
    let text = Config::default().to_text();
    for key in KEYS {
        assert_eq!(KEYS.iter().filter(|k| k.name == key.name).count(), 1, "{} twice", key.name);
        assert!(text.lines().any(|l| l.starts_with(&format!("{} = ", key.name))), "{} is not written", key.name);
    }
    let mut c = Config::default();
    (KEYS.iter().find(|k| k.name == "zoom").unwrap().read)(&mut c, "9");
    assert_eq!(c.score.zoom, limits::ZOOM.hi, "a number is kept in its range");
    (KEYS.iter().find(|k| k.name == "zoom").unwrap().read)(&mut c, "nan");
    assert_eq!(c.score.zoom, limits::ZOOM.hi, "and a bad one changes nothing");
}

#[test]
fn roundtrip() {
    let mut c = Config {
        latency_ms: 12.5,
        latency_engine: 2,
        sync_display: false,
        midi_in_port: "Roland V31 MIDI 1".into(),
        score: PracticeOpts {
            click: false,
            count_in_bars: 2,
            listen_count_in: false,
            break_at_pause: false,
            ramp_percent: 5,
            ramp_passes: 3,
            bars_per_row: 4,
            layout_align_bar: 5,
            ..Default::default()
        },
        rudiments: PracticeOpts { click_volume: 0.25, zoom: 2.0, ..Default::default() },
        metro_ramp_bpm: 4,
        metro_ramp_bars: 8,
        playback_audio: false,
        playback_volume: 0.25,
        playback_midi: true,
        playback_channel: 1,
        audio_output: "Speakers (USB Audio)".into(),
        metro_bpm: 133.5,
        metro_beats: 7,
        metro_sub: Subdivision::Triplets,
        metro_pattern: vec![BeatLevel::Accent, BeatLevel::Off, BeatLevel::Beat],
        hihat_cc_max: 90,
        controller_preset: "Behringer X-Touch Mini".into(),
        controller_port: "X-TOUCH".into(),
        ..Default::default()
    };
    c.note_map.set_lane_notes(Lane::Kick, &[36, 33]);
    c.lane_gain.insert(Lane::Crash1, 0.4);
    c.lane_gain.insert(Lane::Kick, 1.25);
    c.lane_mute.insert(Lane::HiHatClosed);
    c.trigger_enabled = true;
    c.trigger_first = Lane::Ride;
    c.trigger_second = Lane::Snare;
    c.rudiment = 24;
    c.rudiment_repeats = 8;
    c.rudiment_nard_only = true;
    c.rudiment_ladder = true;
    c.rudiment_bpm.insert(24, 72.5);
    let back = Config::from_text(&c.to_text());
    assert_eq!(back, c);
}

#[test]
fn trigger_settings_default_to_off_and_ignore_unknown_instruments() {
    let d = Config::default();
    assert_eq!((d.trigger_enabled, d.trigger_first, d.trigger_second), (false, Lane::Crash1, Lane::Tom1));
    let c = Config::from_text("trigger_enabled = true\ntrigger_first = Splash\ntrigger_second = Nope\n");
    assert!(c.trigger_enabled);
    assert_eq!((c.trigger_first, c.trigger_second), (Lane::Splash, Lane::Tom1), "an unknown name keeps the default");
    let other = Config::from_text("trigger_first = Other\n");
    assert_eq!(other.trigger_first, Lane::Crash1, "\"Other\" is not an instrument to hit");
    assert!(Config::from_text("latency_ms = 5\n").trigger_first == Lane::Crash1, "an old file loads");
}

#[test]
fn rudiment_settings_are_clamped_and_default_when_missing() {
    let c = Config::from_text(
        "rudiment = 99\nrudiment_repeats = 500\nrudiment_bpm.16 = 1000\nrudiment_bpm.99 = 80\nrudiment_bpm.x = 80\n\
         rudiment_best.20 = abc\nrudiment_best.21 = 88\nrudiment_ladder = maybe\n",
    );
    assert_eq!(c.rudiment, 1, "not a rudiment: keeps the default");
    assert_eq!(c.rudiment_repeats, MAX_REPEATS);
    assert_eq!(c.rudiment_bpm.get(&16), Some(&BPM_RANGE.1));
    assert_eq!(c.rudiment_bpm.len(), 1, "unknown rudiments are dropped");
    assert_eq!(c.legacy_best.len(), 1);
    assert_eq!(c.legacy_best.get(&21), Some(&88.0));
    assert!(!c.rudiment_ladder);
    let old = Config::from_text("latency_ms = 5\n");
    assert_eq!((old.rudiment, old.rudiment_repeats), (1, DEFAULT_REPEATS));
    assert!(old.rudiment_bpm.is_empty() && old.legacy_best.is_empty());
    assert!(!Config::default().to_text().contains("rudiment_bpm."), "nothing is written for a rudiment never practised");
}

#[test]
fn mute_and_solo_decide_what_is_heard() {
    let mut c = Config::default();
    c.lane_gain.insert(Lane::Kick, 0.5);
    c.lane_mute.insert(Lane::Snare);
    let none = BTreeSet::new();
    assert_eq!(c.effective_gain(&none, Lane::Kick), 0.5);
    assert_eq!(c.effective_gain(&none, Lane::Snare), 0.0, "muted");
    assert_eq!(c.effective_gain(&none, Lane::Ride), 1.0);
    // Soloing silences everything else, even instruments that are not muted...
    let solo: BTreeSet<Lane> = [Lane::Snare, Lane::Ride].into_iter().collect();
    assert_eq!(c.effective_gain(&solo, Lane::Kick), 0.0);
    assert_eq!(c.effective_gain(&solo, Lane::Ride), 1.0);
    // ...and a solo wins over a mute.
    assert_eq!(c.effective_gain(&solo, Lane::Snare), 1.0);
}

#[test]
fn the_beat_pattern_reads_letters_stops_at_the_first_wrong_one_and_defaults_when_empty() {
    use BeatLevel::*;
    assert_eq!(Config::from_text("metro_pattern = AB-b\n").metro_pattern, [Accent, Beat, Off, Beat]);
    assert_eq!(Config::from_text("metro_pattern = AXB\n").metro_pattern, [Accent], "nothing after a wrong letter is trusted");
    assert!(Config::from_text("metro_pattern =\n").metro_pattern.is_empty());
    assert!(Config::from_text("latency_ms = 5\n").metro_pattern.is_empty(), "an older file has the default pattern");
    assert_eq!(Config::from_text(&format!("metro_pattern = {}\n", "A".repeat(40))).metro_pattern.len(), 12, "at most the longest bar");
}

#[test]
fn the_default_pattern_fills_in_beats_the_pattern_does_not_name_and_is_never_silent() {
    use BeatLevel::*;
    assert_eq!(bar_levels(&[], 4), [Accent, Beat, Beat, Beat]);
    assert_eq!(bar_levels(&[Beat, Off], 3), [Beat, Off, Beat], "a longer bar uses normal beats for the rest");
    assert_eq!(bar_levels(&[Accent, Off, Beat, Off], 2), [Accent, Off], "a shorter bar uses its beginning");
    assert_eq!(bar_levels(&[Off, Off], 2), [Beat, Off], "a bar with no sound at all plays its first beat");
}

#[test]
fn a_click_on_a_beat_moves_it_on_but_never_makes_the_bar_silent() {
    use BeatLevel::*;
    assert_eq!(cycle_beat(&[], 4, 0), [Beat, Beat, Beat, Beat]);
    assert_eq!(cycle_beat(&[Beat, Beat], 2, 1), [Beat, Off]);
    assert_eq!(cycle_beat(&[Beat, Off], 2, 0), [Accent, Off], "the last sounding beat skips silent");
    assert_eq!(cycle_beat(&[Beat, Off], 2, 1), [Beat, Accent]);
    assert_eq!(cycle_beat(&[], 3, 9), [Accent, Beat, Beat], "a beat outside the bar changes nothing");
}

#[test]
fn mixer_layout_and_metronome_settings_are_clamped_and_default_when_missing() {
    let c = Config::from_text(
        "bars_per_row = 99\nlayout_align_bar = 1000000\nmetro_bpm = 5\nmetro_beats = 0\nmetro_sub = 9\n\
         gain.Ride = 9\ngain.Snare = abc\ngain.Nope = 1\nmute.Kick = true\nmute.Snare = maybe\naudio_output =\n",
    );
    assert_eq!((c.score.bars_per_row, c.score.layout_align_bar), (limits::BARS_PER_ROW.hi, 9999));
    assert_eq!((c.metro_bpm, c.metro_beats, c.metro_sub), (20.0, 1, Subdivision::None), "an unknown subdivision keeps the default");
    assert_eq!(c.gain_of(Lane::Ride), MAX_LANE_GAIN);
    assert_eq!(c.gain_of(Lane::Snare), 1.0, "an unreadable gain keeps the default");
    assert!(c.lane_mute.contains(&Lane::Kick) && !c.lane_mute.contains(&Lane::Snare));
    assert_eq!(c.audio_output, "", "an empty device name means the system default");
    // A settings file from before these existed loads with the defaults.
    let old = Config::from_text("latency_ms = 5\n");
    assert_eq!((old.score.bars_per_row, old.score.layout_align_bar, old.metro_bpm, old.metro_beats), (0, 0, 100.0, 4));
    assert!(old.lane_gain.is_empty() && old.lane_mute.is_empty() && old.audio_output.is_empty());
    assert_eq!(
        (old.controller_preset.as_str(), old.controller_port.as_str()),
        (DEFAULT_CONTROLLER, ""),
        "the X-Touch Mini unless another is chosen"
    );
    assert!(Config::from_text("controller_preset = \n").controller_preset.is_empty(), "\"none\" stays chosen");
    // Defaults are not written out for the mixer.
    assert!(!Config::default().to_text().contains("gain."));
}

#[test]
fn recent_files_keep_order_without_duplicates() {
    let mut c = Config::default();
    for p in ["a.musicxml", "b.musicxml", "c.musicxml", "a.musicxml"] {
        c.remember_recent(p);
    }
    assert_eq!(c.recent_files, ["a.musicxml", "c.musicxml", "b.musicxml"]);
    // The list survives a save and load in the same order, including paths with spaces and '='.
    c.remember_recent("D:\\My scores\\a=b.musicxml");
    assert_eq!(Config::from_text(&c.to_text()).recent_files, c.recent_files);
    for i in 0..2 * MAX_RECENT {
        c.remember_recent(&format!("score{i}.musicxml"));
    }
    assert_eq!(c.recent_files.len(), MAX_RECENT);
    assert_eq!(c.recent_files[0], format!("score{}.musicxml", 2 * MAX_RECENT - 1));
    // A hand-edited file with too many or repeated entries is cut down.
    let many: String = (0..30).map(|i| format!("recent = f{}.xml\n", i % 15)).collect();
    assert_eq!(Config::from_text(&many).recent_files.len(), MAX_RECENT);
    if cfg!(windows) {
        c.remember_recent("D:\\Scores\\Beat.musicxml");
        c.remember_recent("d:\\scores\\beat.musicxml");
        assert_eq!(c.recent_files.iter().filter(|p| p.to_lowercase() == "d:\\scores\\beat.musicxml").count(), 1);
    }
}

#[test]
fn playback_settings_are_clamped_and_default_when_missing() {
    let c = Config::from_text("playback_volume = 7\nplayback_channel = 99\nplayback_audio = nonsense\n");
    assert_eq!(c.playback_volume, 1.0);
    assert_eq!(c.playback_channel, 16);
    assert!(c.playback_audio, "an unreadable value keeps the default");
    // A settings file from before playback existed still loads.
    let old = Config::from_text("latency_ms = 5\n");
    assert_eq!((old.playback_audio, old.playback_midi, old.playback_channel), (true, false, 10));
}

#[test]
fn a_score_keeps_its_row_layout() {
    let mut c = Config::default();
    let four = RowLayout { bars_per_row: 4, align_bar: 0 };
    c.remember_layout("C:/Scores/My rock beat.musicxml", four);
    c.remember_layout("D:/other.mxl", RowLayout { bars_per_row: 2, align_bar: 3 });
    assert_eq!(c.layout_of("C:/Scores/My rock beat.musicxml"), Some(four));
    assert_eq!(c.layouts[0].0, "D:/other.mxl", "the latest change is first");
    // The file keeps both, also a path with spaces.
    let back = Config::from_text(&c.to_text());
    assert_eq!(back.layouts, c.layouts);
    // The automatic layout is the default: it is forgotten, not kept.
    c.remember_layout("D:/other.mxl", RowLayout::default());
    assert_eq!(c.layout_of("D:/other.mxl"), None);
    assert_eq!(c.layouts.len(), 1);
    assert!(!Config::default().to_text().contains("layout ="), "nothing is written for a score never laid out");
}

#[test]
fn bad_layout_lines_are_ignored_and_the_list_is_capped() {
    let c = Config::from_text("layout = x 2 a.xml\nlayout = 3\nlayout = 3 4 \nlayout = 99 99999 big.xml\nlayout = 0 0 auto.xml\n");
    assert_eq!(
        c.layouts,
        vec![("big.xml".to_string(), RowLayout { bars_per_row: limits::BARS_PER_ROW.hi, align_bar: 9999 })],
        "clamped; auto is not kept"
    );
    let mut c = Config::default();
    for i in 0..MAX_LAYOUTS + 5 {
        c.remember_layout(&format!("score{i}.xml"), RowLayout { bars_per_row: 2, align_bar: 0 });
    }
    assert_eq!(c.layouts.len(), MAX_LAYOUTS);
    assert_eq!(c.layouts[0].0, format!("score{}.xml", MAX_LAYOUTS + 4), "the oldest ones go");
}

#[test]
fn a_latency_set_with_another_engine_is_stale() {
    let mut c = Config::default();
    assert!(!c.latency_is_stale(2), "zero says nothing");
    c.latency_ms = 24.0;
    assert!(c.latency_is_stale(2), "an old file has no engine recorded");
    c.latency_engine = 2;
    assert!(!c.latency_is_stale(2));
    assert!(c.latency_is_stale(3), "and a newer engine makes it stale again");
    let old = Config::from_text("latency_ms = 5\n");
    assert_eq!((old.latency_engine, old.latency_is_stale(2)), (0, true));
    assert_eq!(Config::from_text(&c.to_text()).latency_engine, 2);
}

#[test]
fn the_display_follows_the_latency_only_when_it_is_meant_for_this_engine() {
    let c = Config { latency_ms: 45.0, latency_engine: 2, ..Default::default() };
    assert_eq!(c.display_delay(2), 0.045);
    assert_eq!(c.display_delay(3), 0.0, "a latency from another engine says nothing about this one");
    assert_eq!(Config { sync_display: false, ..c.clone() }.display_delay(2), 0.0);
    assert_eq!(Config { latency_ms: -20.0, latency_engine: 2, ..Default::default() }.display_delay(2), 0.0, "early is not drawn");
    assert_eq!(Config { latency_ms: 200.0, latency_engine: 2, ..Default::default() }.display_delay(2), 0.15);
}

#[test]
fn the_subdivision_is_stored_by_name_and_the_old_numbers_still_read() {
    let mut c = Config { metro_sub: Subdivision::Triplets, ..Config::default() };
    let text = c.to_text();
    assert!(text.contains("metro_sub = triplets"), "{text}");
    assert_eq!(Config::from_text(&text).metro_sub, Subdivision::Triplets);
    // Files up to 0.10.3 stored the position in the list: 0 none, 1 eighths, 2 triplets, 3 sixteenths.
    for (old, now) in [("0", Subdivision::None), ("1", Subdivision::Eighths), ("2", Subdivision::Triplets), ("3", Subdivision::Sixteenths)]
    {
        assert_eq!(Config::from_text(&format!("metro_sub = {old}\n")).metro_sub, now);
    }
    c.metro_sub = Subdivision::Sixteenths;
    assert_eq!(Config::from_text("metro_sub = sixteenths\n").metro_sub, c.metro_sub);
}

#[test]
fn the_default_volume_of_an_instrument_is_not_stored() {
    let mut c = Config::default();
    c.set_gain(Lane::Ride, 0.5);
    assert_eq!(c.gain_of(Lane::Ride), 0.5);
    c.set_gain(Lane::Ride, 1.004);
    assert!(c.lane_gain.is_empty(), "back to the default leaves nothing");
    c.set_gain(Lane::Snare, 99.0);
    assert_eq!(c.gain_of(Lane::Snare), MAX_LANE_GAIN, "kept in range");
}

#[test]
fn the_midi_clock_is_off_by_default_and_its_start_is_stored_by_name() {
    let d = Config::default();
    assert_eq!((d.midi_clock, d.midi_clock_start, d.midi_clock_position), (false, ClockStart::CountIn, false));
    let c = Config { midi_clock: true, midi_clock_start: ClockStart::Downbeat, midi_clock_position: true, ..Config::default() };
    let text = c.to_text();
    assert!(text.contains("midi_clock_start = downbeat"), "{text}");
    assert_eq!(Config::from_text(&text), c);
    assert_eq!(
        Config::from_text("midi_clock_start = nowhere\n").midi_clock_start,
        ClockStart::CountIn,
        "an unknown name keeps the default"
    );
    assert!(!Config::from_text("latency_ms = 5\n").midi_clock, "an old file loads");
}

#[test]
fn the_setting_of_the_removed_metronome_preview_is_ignored_in_an_old_file() {
    let c = Config::from_text("metro_preview = true\nmetro_bpm = 90\n");
    assert_eq!(c.metro_bpm, 90.0, "the rest of the file is read");
}

#[test]
fn the_number_of_passes_steps_from_one_to_unlimited_and_is_stored_by_name() {
    assert_eq!(Config::default().score.passes, Passes::ONCE);
    assert!(!Passes::ONCE.is_repeating() && Passes::Count(2).is_repeating() && Passes::Unlimited.is_repeating());
    // The pass after the one with this index.
    assert!(!Passes::ONCE.more_after(0));
    assert!(Passes::Count(3).more_after(0) && Passes::Count(3).more_after(1) && !Passes::Count(3).more_after(2));
    assert!(Passes::Unlimited.more_after(1_000_000));
    // Steps stop at both ends, and one past the most is unlimited.
    assert_eq!(Passes::ONCE.stepped(-1), Passes::ONCE);
    assert_eq!(Passes::ONCE.stepped(1), Passes::Count(2));
    assert_eq!(Passes::Count(Passes::MAX).stepped(1), Passes::Unlimited);
    assert_eq!(Passes::Unlimited.stepped(1), Passes::Unlimited);
    assert_eq!(Passes::Unlimited.stepped(-1), Passes::Count(Passes::MAX));
    assert_eq!(Passes::ONCE.stepped(500), Passes::Unlimited);
    // A new session keeps a count and drops unlimited.
    assert_eq!(Passes::Count(4).at_start(), Passes::Count(4));
    assert_eq!(Passes::Unlimited.at_start(), Passes::ONCE);
    // A count outside the range is kept in it.
    assert_eq!(Passes::new(0), Passes::ONCE);
    assert_eq!(Passes::new(1000), Passes::Count(Passes::MAX));
    // In the file: the number or the word; nonsense keeps the default.
    for (passes, text) in [(Passes::Count(4), "passes = 4"), (Passes::Unlimited, "passes = unlimited")] {
        let c = Config { score: PracticeOpts { passes, ..Default::default() }, ..Config::default() };
        assert!(c.to_text().contains(text), "{}", c.to_text());
        assert_eq!(Config::from_text(&c.to_text()).score.passes, passes);
    }
    assert_eq!(Config::from_text("passes = many\n").score.passes, Passes::ONCE);
    assert_eq!(Config::from_text("passes = 500\n").score.passes, Passes::Count(Passes::MAX));
}

#[test]
fn keeping_the_screen_awake_is_on_by_default_and_a_file_without_it_keeps_it_on() {
    assert!(Config::default().keep_awake);
    assert!(Config::from_text("latency_ms = 5\n").keep_awake, "an old file has no line for it");
    let off = Config { keep_awake: false, ..Config::default() };
    assert!(off.to_text().contains("keep_awake = false"));
    assert!(!Config::from_text(&off.to_text()).keep_awake);
}

#[test]
fn each_tab_has_its_own_practice_settings_and_an_older_file_gives_both_the_shared_ones() {
    let old = Config::from_text("count_in_bars = 2\nmetronome_during_take = false\nclick_volume = 0.8\nzoom = 1.5\n");
    assert_eq!(old.score, old.rudiments, "both start from what was shared");
    assert_eq!((old.rudiments.count_in_bars, old.rudiments.click, old.rudiments.zoom), (2, false, 1.5));
    assert_eq!(old.metro_volume, 0.8);

    let mut c = old.clone();
    c.rudiments.count_in_bars = 0;
    c.rudiments.passes = Passes::Unlimited;
    c.metro_volume = 0.2;
    let read = Config::from_text(&c.to_text());
    assert_eq!((read.score.count_in_bars, read.rudiments.count_in_bars), (2, 0), "they stay apart in the file");
    assert_eq!(read, c);
}
