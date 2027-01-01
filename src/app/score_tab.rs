//! The Score tab: the transport row, the switches and the score itself.

use egui::{Color32, RichText};

use super::trigger::TriggerHint;
use crate::analysis::Grade;
use crate::config::{limits, PracticeOpts};
use crate::controller::Action;
use crate::render::{self, LayoutOpts, PlayedNote, ScoreView};
use crate::theme;
use crate::units::Seconds;
use crate::widgets;

use super::session::score_q;
use super::take::signed_secs;
use super::{DrumApp, TAKE_LINE_HEIGHT};

/// The window widths from which the title stands beside the buttons, and from which the groups of
/// the control deck stand in one row.
const TITLE_BESIDE_BUTTONS: f32 = 1100.0;
const ALL_GROUPS_IN_A_ROW: f32 = 1060.0;
/// The room of a caption and of a value box beside a slider of the deck.
const CAPTION: f32 = 74.0;
const VALUE_BOX: f32 = 96.0;
const ZOOM_SLIDER: f32 = 110.0;

/// The measures of a score, for the control deck: a rudiment is always played whole.
#[derive(Clone, Copy)]
pub(super) struct Ranged {
    n_measures: usize,
    base_bpm: f64,
}

/// A group of the control deck.
#[derive(Clone, Copy)]
enum Group {
    Measures,
    Rudiment,
    Tempo,
    Passes,
    Sound,
}

impl Group {
    fn title(self) -> &'static str {
        match self {
            Group::Measures => "Measures",
            Group::Rudiment => "Rudiment",
            Group::Tempo => "Tempo",
            Group::Passes => "Passes",
            Group::Sound => "Sound",
        }
    }
}

fn group_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).small().strong());
}

/// How often the measures are gone through, and what happens around each pass.
fn passes_group(ui: &mut egui::Ui, rows: egui::Grid, running: bool, o: &mut PracticeOpts) {
    group_title(ui, "Passes");
    ui.add_enabled_ui(!running, |ui| {
        rows.show(ui, |ui| {
            ui.label("passes");
            widgets::passes(ui, &mut o.passes);
            ui.end_row();
            let unit = if o.count_in_bars == 1 { " bar" } else { " bars" };
            widgets::Slider::new("count-in", &mut o.count_in_bars, limits::COUNT_IN_BARS.range()).suffix(unit).show_in_grid(ui);
            ui.end_row();
        });
        // Outside the grid: beside the caption column the two boxes would not fit a narrow group.
        ui.horizontal(|ui| {
            ui.checkbox(&mut o.listen_count_in, "in Listen").on_hover_text(
                "Start Listen with the count-in too. A recording always has one; switch this off to hear the music at once.",
            );
            ui.add_enabled(o.passes.is_repeating(), egui::Checkbox::new(&mut o.tap_n_go, "tap'n'go"))
                .on_hover_text(
                    "With more than one pass, the recording waits after each one, so you can look at it; a hit on any pad starts the next",
                )
                .on_disabled_hover_text("For recordings of more than one pass (see passes)");
        });
    });
}

/// What to do with the measure that was clicked.
#[derive(Clone, Copy)]
enum Pick {
    Start,
    End,
    Only,
    All,
}

impl DrumApp {
    pub(super) fn score_tab(&mut self, ui: &mut egui::Ui) {
        let Some(score) = self.practice.score.as_ref() else {
            self.welcome_panel(ui);
            return;
        };
        let n_measures = score.measures().len();
        let running = self.recording();
        let base_bpm = score.tempo.bpm_at(score.measures()[self.practice.range_from.min(n_measures - 1)].start_q);
        let title = score.title.clone();
        let part = score.part_name.clone();
        let warnings = score.warnings.clone();

        // Drawn larger than the rest of the UI because these are used with the mouse from a drum
        // stool; the wheel tunes any slider under the pointer.
        ui.scope(|ui| {
            widgets::roomy(ui);
            self.transport_row(ui, running, n_measures, Some((&title, &part)));
        });
        for w in &warnings {
            widgets::note(ui, format!("⚠ {w}"), theme::AMBER);
        }
        ui.scope(|ui| {
            widgets::roomy(ui);
            self.control_deck(ui, running, Some(Ranged { n_measures, base_bpm }));
        });
        self.score_body(ui, running, n_measures);
    }

    /// The first row of the Score and Rudiments tabs: record and listen, the title of the score (if
    /// given), and at the right end how the score is shown (zoom, follow, layout).
    pub(super) fn transport_row(&mut self, ui: &mut egui::Ui, running: bool, n_measures: usize, title: Option<(&str, &str)>) {
        // In a narrow window the title has a line of its own, above the buttons.
        let narrow = ui.available_width() < TITLE_BESIDE_BUTTONS;
        let heading = |ui: &mut egui::Ui, (title, part): (&str, &str)| {
            ui.add(egui::Label::new(RichText::new(title).heading()).truncate());
            if !part.is_empty() {
                ui.add(egui::Label::new(RichText::new(part).weak()).truncate());
            }
        };
        if let Some(title) = title.filter(|_| narrow) {
            ui.horizontal(|ui| heading(ui, title));
        }
        // Edited on a copy and put back at the end: the buttons of this row borrow the whole app.
        let mut o = self.opts().clone();
        let mut relaid = false;
        ui.horizontal(|ui| {
            if running {
                if ui.button(RichText::new("⏹ Stop (Esc)").strong()).clicked() {
                    self.press(Action::Stop);
                }
            } else {
                let record = egui::Button::new(RichText::new("⏺ Record (R)").strong().color(theme::RED));
                if ui.add(record).clicked() {
                    self.press(Action::Record);
                }
            }
            if self.playback.is_listening() {
                if ui.button(RichText::new("⏹ Stop listening (L)").strong()).clicked() {
                    self.press(Action::Listen);
                }
            } else if ui
                .add_enabled(!running, egui::Button::new(RichText::new("⏵ Listen (L)").strong()))
                .on_hover_text("Hear the selected measures at the chosen tempo, with the count-in and click, before you play them")
                .clicked()
            {
                self.press(Action::Listen);
            }
            // The rest is laid out from the right end, so the view controls stay put whatever the
            // title and the position of Listen take.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.is_midi_score() {
                    self.midi_import_menu(ui);
                }
                ui.menu_button("Layout", |ui| {
                    ui.set_min_width(320.0);
                    let bars = widgets::Slider::new("bars per row", &mut o.bars_per_row, limits::BARS_PER_ROW.range())
                        .zero_text("auto")
                        .show(ui);
                    let align = widgets::Slider::new("start a row at bar", &mut o.layout_align_bar, 0..=n_measures).zero_text("off").show(ui);
                    relaid = bars.changed() || align.changed();
                    ui.checkbox(&mut o.break_at_pause, "new row after a pause")
                        .on_hover_text("A bar that ends with a rest (and no note in any voice during it) is the last of its row; the score goes on in the next row.");
                    let printed = self
                        .practice
                        .score
                        .as_ref()
                        .and_then(|s| s.measures().get(o.layout_align_bar.wrapping_sub(1)))
                        .map(|m| m.number.clone());
                    if let Some(number) = printed {
                        widgets::hint(ui, format!("Bar {} of the score as shown, printed as bar {number} in the file.", o.layout_align_bar));
                    }
                    widgets::hint(ui, "With a fixed number of bars per row every bar has the same width and the zoom no longer matters. Each score keeps its own layout.");
                });
                ui.checkbox(&mut self.practice.follow, "follow");
                // With a fixed number of bars per row the bars fill the width: nothing to zoom.
                let auto_rows = o.bars_per_row == 0;
                ui.scope(|ui| {
                    ui.spacing_mut().slider_width = ZOOM_SLIDER;
                    let size = egui::vec2(ZOOM_SLIDER + 130.0, ui.spacing().interact_size.y);
                    ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(auto_rows, |ui| {
                            widgets::Slider::new("zoom", &mut o.zoom, limits::ZOOM.range()).step(0.05).show(ui);
                        })
                        .response
                        .on_disabled_hover_text("Zoom sets how wide a bar is drawn when the rows are automatic. With a fixed number of bars per row (Layout menu) the bars fill the width instead; set bars per row to auto to use the zoom.");
                    });
                });
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if let Some(title) = title.filter(|_| !narrow) {
                        ui.separator();
                        heading(ui, title);
                    }
                    // Where Listen is in the music.
                    let position = self.listen_position().unwrap_or_default();
                    ui.add(egui::Label::new(RichText::new(position).weak()).truncate());
                });
            });
        });
        // The buttons pressed above may have changed other settings: only those of this row are put back.
        let now = self.opts_mut();
        (now.zoom, now.bars_per_row, now.layout_align_bar, now.break_at_pause) =
            (o.zoom, o.bars_per_row, o.layout_align_bar, o.break_at_pause);
        if relaid {
            self.keep_layout();
        }
    }

    /// The settings of a run, in groups side by side whose sliders line up: which measures (for a
    /// score), how fast, how often, and what is heard. Four columns, or two in a narrow window.
    pub(super) fn control_deck(&mut self, ui: &mut egui::Ui, running: bool, ranged: Option<Ranged>) {
        let groups: &[Group] = if ranged.is_some() {
            &[Group::Measures, Group::Tempo, Group::Passes, Group::Sound]
        } else {
            &[Group::Rudiment, Group::Tempo, Group::Passes, Group::Sound]
        };
        let gap = ui.spacing().item_spacing.x;
        let columns = if ui.available_width() >= ALL_GROUPS_IN_A_ROW { groups.len() } else { 2 };
        let margin = egui::Margin::symmetric(10.0, 6.0);
        let width = ((ui.available_width() - gap * (columns - 1) as f32) / columns as f32 - margin.sum().x - 2.0).floor();
        let mut o = self.opts().clone();
        for row in groups.chunks(columns) {
            ui.horizontal_top(|ui| {
                for &group in row {
                    egui::Frame::group(ui.style()).inner_margin(margin).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            // The rows stand a little closer than elsewhere: the score wants the height.
                            ui.spacing_mut().item_spacing.y = 5.0;
                            // A caption and a value box stand beside each slider.
                            ui.spacing_mut().slider_width = (width - CAPTION - VALUE_BOX).clamp(60.0, 320.0);
                            let rows = egui::Grid::new(group.title())
                                .num_columns(2)
                                .min_col_width(CAPTION - gap)
                                .spacing(ui.spacing().item_spacing);
                            match (group, ranged) {
                                (Group::Measures, Some(r)) => self.measures_group(ui, rows, running, r.n_measures),
                                (Group::Rudiment, _) => self.rudiment_group(ui, rows, running),
                                (Group::Tempo, _) => self.tempo_group(ui, rows, running, ranged.map(|r| r.base_bpm), &mut o),
                                (Group::Passes, _) => passes_group(ui, rows, running, &mut o),
                                _ => self.sound_group(ui, rows, running, &mut o),
                            }
                        });
                    });
                }
            });
        }
        // Click and notes are changed by `press`, which has written them to the settings itself.
        let now = self.opts_mut();
        (now.ramp_percent, now.ramp_passes, now.passes, now.count_in_bars) = (o.ramp_percent, o.ramp_passes, o.passes, o.count_in_bars);
        (now.listen_count_in, now.tap_n_go, now.click_volume) = (o.listen_count_in, o.tap_n_go, o.click_volume);
    }

    fn measures_group(&mut self, ui: &mut egui::Ui, rows: egui::Grid, running: bool, n_measures: usize) {
        let mut from = self.practice.range_from + 1;
        let mut to = self.practice.range_to + 1;
        group_title(ui, "Measures");
        ui.add_enabled_ui(!running, |ui| {
            rows.show(ui, |ui| {
                widgets::Slider::new("from", &mut from, 1..=n_measures).show_in_grid(ui);
                ui.end_row();
                widgets::Slider::new("to", &mut to, 1..=n_measures).show_in_grid(ui);
                ui.end_row();
                ui.label("");
                if ui.button("Whole score").clicked() {
                    (from, to) = (1, n_measures);
                }
                ui.end_row();
            });
        });
        self.practice.range_from = from - 1;
        self.practice.range_to = (to - 1).max(self.practice.range_from);
    }

    /// The tempo of the practice and Listen's ramp. `base_bpm` is the written tempo of a score,
    /// whose practice tempo is a percentage of it.
    fn tempo_group(&mut self, ui: &mut egui::Ui, rows: egui::Grid, running: bool, base_bpm: Option<f64>, o: &mut PracticeOpts) {
        match base_bpm {
            Some(base) => group_title(ui, &format!("Tempo · {:.0} BPM", self.practice.tempo.bpm(base))),
            None => group_title(ui, "Tempo"),
        };
        ui.add_enabled_ui(!running, |ui| {
            rows.show(ui, |ui| {
                let (lo, hi) = self.practice.tempo.range();
                let mut value = self.practice.tempo.value();
                // A rudiment's tempo is in BPM, a score's in per cent.
                let unit = if base_bpm.is_some() { self.practice.tempo.unit() } else { " BPM" };
                widgets::Slider::new("tempo", &mut value, lo..=hi).suffix(unit).show_in_grid(ui);
                self.practice.tempo = self.practice.tempo.with_value(value);
                ui.end_row();
                widgets::Slider::new("ramp +", &mut o.ramp_percent, limits::RAMP_PERCENT.range())
                    .suffix(" %")
                    .zero_text("off")
                    .show_in_grid(ui)
                    .on_hover_text("With more than one pass, Listen gets faster by this many per cent of the written tempo every few passes (up to three times the starting tempo). Takes effect at the next start.");
                ui.end_row();
                // Always there, greyed without a ramp, so that nothing moves.
                ui.add_enabled_ui(o.ramp_percent > 0, |ui| ui.label("every"));
                ui.add_enabled_ui(o.ramp_percent > 0, |ui| {
                    widgets::Slider::new("", &mut o.ramp_passes, limits::RAMP_PASSES.range()).suffix(" passes").show(ui);
                });
                ui.end_row();
            });
        });
    }

    /// What is heard. All but the notes can be changed while the music plays.
    fn sound_group(&mut self, ui: &mut egui::Ui, rows: egui::Grid, running: bool, o: &mut PracticeOpts) {
        group_title(ui, "Sound");
        rows.show(ui, |ui| {
            // The switches are the same commands as the keys and the controller's buttons: a click
            // only asks for the change, `press` makes it.
            let mut click = self.opts().click;
            ui.label("click (K)");
            if ui
                .checkbox(&mut click, "on")
                .on_hover_text("Switch the metronome on or off at any time, also while playing or recording. The count-in always sounds.")
                .changed()
            {
                self.press(Action::Click);
            }
            ui.end_row();
            widgets::Slider::new("volume", &mut o.click_volume, limits::CLICK_VOLUME.range()).step(0.02).show_in_grid(ui);
            ui.end_row();
            let mut notes = self.practice.notes;
            ui.label("notes");
            if ui
                .add_enabled(!running, egui::Checkbox::new(&mut notes, "in Listen"))
                .on_hover_text("Play the notes of the score in Listen. Switch them off to use Listen as a click track.")
                .changed()
            {
                self.press(Action::Notes);
            }
            ui.end_row();
        });
    }

    /// The take's live figures, the colour legend and the score with the notes played, shared by
    /// the Score and Rudiments tabs.
    pub(super) fn score_body(&mut self, ui: &mut egui::Ui, running: bool, n_measures: usize) {
        // Count-in / live stats line. Its height is reserved (the big count-in number is taller
        // than the rest), also with no take, so nothing below it moves when a take starts or ends.
        ui.horizontal(|ui| {
            ui.set_min_height(TAKE_LINE_HEIGHT);
            if let Some(take) = self.practice.take.as_ref() {
                let r = &take.report();
                if take.is_running() {
                    let el = signed_secs(self.shown_now(), take.zero());
                    if el < Seconds::ZERO {
                        let beats_left = (-el / take.count_in_beat_sec()).ceil() as i64;
                        ui.label(RichText::new(format!("Count-in… {beats_left}")).size(22.0).strong().color(theme::ACCENT));
                    } else {
                        ui.label(RichText::new("⏺ REC").strong().color(theme::RED));
                    }
                } else {
                    ui.label(RichText::new(self.take_name(take.number())).strong());
                }
                if r.evaluated > 0 {
                    ui.label(RichText::new(format!("{:.0} {}", r.overall, r.letter())).size(18.0).strong());
                    // A rudiment says which hand plays what: each is rated too.
                    for (hand, hs) in r.hands.iter().filter(|(_, hs)| hs.expected > 0) {
                        ui.label(RichText::new(format!("{} {:.0} {}", hand.letter(), hs.score, hs.letter())).strong())
                            .on_hover_text(format!("{}: accuracy {:.0}%, by the written sticking", hand.label(), hs.accuracy * 100.0));
                    }
                    ui.label(format!(
                        "accuracy {:.0}% · {} perfect · {} good · {} ok · {} wrong pad · {} missed · {} extra · timing {:+.0} ± {:.0} ms",
                        r.accuracy * 100.0,
                        r.perfect,
                        r.good,
                        r.ok,
                        r.wrong_pad,
                        r.missed,
                        r.extra,
                        r.mean_dt_ms,
                        r.std_dt_ms
                    ));
                }
            }
        });
        ui.horizontal(|ui| {
            let legend = |ui: &mut egui::Ui, c: Color32, t: &str| {
                ui.label(RichText::new("■").color(c));
                ui.label(RichText::new(t).small());
            };
            legend(ui, theme::GREEN, "perfect");
            legend(ui, theme::LIGHT_GREEN, "good");
            legend(ui, theme::AMBER, "ok");
            legend(ui, theme::ORANGE, "wrong pad");
            legend(ui, theme::RED, "missed / extra");
            if let Some(fit) = self.view.fit_bars {
                let msg = format!("· {} bars per row do not fit at this width: showing {fit}", self.opts().bars_per_row);
                widgets::note(ui, msg, theme::AMBER);
            }
            // Last, and cut short in a narrow window (the whole text then shows on hover).
            let help = "· click a measure to start there, shift+click to set the end, right-click for a menu · mouse wheel over a slider fine-tunes it";
            ui.add(egui::Label::new(RichText::new(help).small().weak()).truncate());
        });
        // On a line of its own: it grows while the trigger waits for the second hit.
        if let Some(TriggerHint { text, armed }) = self.trigger_hint() {
            let (color, text) =
                if armed { (theme::GREEN, format!("{text}: waiting for the second hit")) } else { (ui.visuals().weak_text_color(), text) };
            widgets::note(ui, text.trim_start_matches("· "), color);
        }
        ui.separator();

        let shown = self.take_shown();
        let (played, grades): (&[PlayedNote], &[Option<Grade>]) = shown.as_deref().map_or((&[], &[]), |s| (&s.played, &s.grades));
        let listen_q = self.listen_playhead();
        let score = self.practice.score.as_ref().unwrap();
        let playhead = match (self.practice.take.as_ref().filter(|t| t.is_running()), listen_q) {
            (Some(t), _) => Some(score_q(score, t, signed_secs(self.shown_now(), t.zero()))),
            (None, q) => q,
        };
        let o = self.opts();
        let view = ScoreView {
            score,
            score_gen: self.score_gen,
            grades,
            played,
            playhead_q: playhead,
            range: (self.practice.range_from, self.practice.range_to),
            zoom: o.zoom,
            follow: self.practice.follow && (running || self.playback.is_listening()),
            layout: LayoutOpts {
                bars_per_row: o.bars_per_row,
                align_bar: o.layout_align_bar,
                break_at_pause: o.break_at_pause,
                only: None,
            },
        };
        let out =
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| render::show(ui, &view, &mut self.score_cache)).inner;
        self.view.fit_bars = out.fit_bars;
        if let (Some((mi, shift)), false) = (out.clicked_measure, running) {
            self.pick_measure(mi, if shift { Pick::End } else { Pick::Start }, n_measures);
        }
        if out.menu_measure.is_some() {
            self.view.menu_measure = out.menu_measure;
        }
        if let Some(response) = out.response {
            response.context_menu(|ui| self.range_menu(ui, running, n_measures));
        }
    }

    /// The context menu of the score: where the selected measures start and stop.
    fn range_menu(&mut self, ui: &mut egui::Ui, running: bool, n_measures: usize) {
        let Some(mi) = self.view.menu_measure.filter(|&m| m < n_measures) else {
            ui.close_menu();
            return;
        };
        let number = self.practice.score.as_ref().map(|s| s.measures()[mi].number.clone()).unwrap_or_default();
        widgets::roomy(ui);
        ui.set_min_width(220.0);
        ui.label(RichText::new(format!("Measure {number}")).strong());
        if running {
            widgets::hint(ui, "Locked while a take is recording.");
            return;
        }
        for (pick, text) in
            [(Pick::Start, "⏵ Start here"), (Pick::End, "⏹ Stop here"), (Pick::Only, "Only this measure"), (Pick::All, "The whole score")]
        {
            if ui.button(text).clicked() {
                self.pick_measure(mi, pick, n_measures);
                self.status_range();
                ui.close_menu();
            }
        }
    }

    /// Changes the selected measures as a click on measure `mi` (of `n`) asks. A start after the
    /// end moves the end to the last measure; an end before the start moves the start to the first.
    fn pick_measure(&mut self, mi: usize, pick: Pick, n: usize) {
        let (from, to) = (self.practice.range_from, self.practice.range_to);
        (self.practice.range_from, self.practice.range_to) = match pick {
            Pick::Start => (mi, if to < mi { n - 1 } else { to }),
            Pick::End => (if from > mi { 0 } else { from }, mi),
            Pick::Only => (mi, mi),
            Pick::All => (0, n - 1),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Tab;
    use crate::config::Config;

    #[test]
    fn a_start_or_a_stop_chosen_on_a_measure_keeps_the_range_in_order() {
        let mut app = DrumApp::with_config(Config::default());
        let mut pick = |from, to, mi, what| {
            (app.practice.range_from, app.practice.range_to) = (from, to);
            app.pick_measure(mi, what, 8);
            (app.practice.range_from, app.practice.range_to)
        };
        assert_eq!(pick(0, 7, 3, Pick::Start), (3, 7));
        assert_eq!(pick(0, 2, 5, Pick::Start), (5, 7), "a start past the end: to the last measure");
        assert_eq!(pick(0, 7, 3, Pick::End), (0, 3));
        assert_eq!(pick(4, 7, 2, Pick::End), (0, 2), "a stop before the start: from the first measure");
        assert_eq!(pick(0, 7, 4, Pick::Only), (4, 4));
        assert_eq!(pick(4, 4, 1, Pick::All), (0, 7));
    }

    #[test]
    fn nothing_on_the_score_and_rudiments_tabs_runs_off_the_right_edge() {
        let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("basic_rock_beat.musicxml");
        for (tab, timed) in [(Tab::Score, false), (Tab::Rudiments, false), (Tab::Rudiments, true)] {
            for width in [760.0_f32, 900.0, 1100.0, 1280.0, 1920.0] {
                let mut app = DrumApp::with_config(Config::default());
                app.open_file(&sample);
                app.cfg.rudiment_timed = timed;
                app.show_tab(tab);
                let ctx = egui::Context::default();
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 800.0));
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                let mut over = 0.0;
                for _ in 0..3 {
                    let _ = ctx.run(input.clone(), |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            let room = ui.max_rect().right();
                            match tab {
                                Tab::Rudiments => app.rudiments_tab(ui),
                                _ => app.score_tab(ui),
                            }
                            over = ui.min_rect().right() - room;
                        });
                    });
                }
                assert!(over <= 0.5, "{width}: {over} points too wide");
            }
        }
    }
}
