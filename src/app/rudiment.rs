//! The Rudiments tab: one of the 40 PAS rudiments, repeated, drawn on the staff like a score,
//! played along with the click and graded like a take. The rudiment is built into a `Score` (see
//! `crate::rudiments`) that lives in the practice fields of `DrumApp` while the tab is shown, so
//! Listen, takes, the Results tab and the controller work on it as on a loaded file.

use egui::RichText;

use super::{DrumApp, Source, Tab, CLEAN_TAKE};
use crate::practice_tempo::PracticeTempo;
use crate::rudiments::{self, Family, Lead, Rudiment, MAX_REPEATS, MAX_SECONDS, MIN_SECONDS};
use crate::theme;
use crate::widgets;

/// The practice tempo of a rudiment, in BPM. (The rudiment scores are written at 100 BPM, so
/// the practice tempo in percent is the BPM.)
/// How much the tempo goes up after a clean take when the ladder is on.
const LADDER_STEP: f32 = 5.0;

/// The width of the button that switches between repetitions and time.
const TOGGLE_WIDTH: f32 = 72.0;

/// What the Rudiments tab remembers while the program runs (the chosen rudiment and its
/// repetitions are settings, kept in `Config`).
/// What a rudiment's score was built from: the rudiment, the repetitions and the lead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BuiltRudiment {
    number: u8,
    repeats: usize,
    lead: Lead,
}

#[derive(Default)]
pub(super) struct TabState {
    /// A lead other than the rudiment's own.
    pub lead: Option<Lead>,
    /// What is typed into the search box of the list.
    filter: String,
    /// What the score was built from.
    built: Option<BuiltRudiment>,
}

/// What the rudiment picker was asked for in one frame.
struct Picked {
    /// A rudiment chosen from the list.
    chosen: Option<u8>,
    /// Prev (-1) or Next (1).
    steps: i32,
}

impl DrumApp {
    pub(super) fn rudiment(&self) -> &'static Rudiment {
        rudiments::by_number(self.cfg.rudiment).unwrap_or(&rudiments::all()[0])
    }

    pub(super) fn rudiment_lead(&self) -> Lead {
        self.rud.lead.unwrap_or_else(|| self.rudiment().default_lead())
    }

    /// How many times the pattern is played in one pass: what is set, or what comes nearest to the
    /// time set at the tempo in force.
    fn rudiment_bars(&self) -> usize {
        if self.cfg.rudiment_timed {
            self.rudiment().repeats_for(self.cfg.rudiment_seconds, f64::from(self.practice.tempo.value()))
        } else {
            self.cfg.rudiment_repeats
        }
    }

    /// Shows `tab`, with the practice source it belongs to in place.
    pub(super) fn show_tab(&mut self, tab: Tab) {
        self.view.tab = tab;
        self.sync_source();
    }

    /// Puts the right practice source in place for the tab that is showing, and keeps the
    /// rudiment's score up to date.
    pub(super) fn sync_source(&mut self) {
        match self.view.tab {
            Tab::Score => self.activate(Source::Score),
            Tab::Rudiments => {
                self.activate(Source::Rudiments);
                self.ensure_rudiment();
            }
            _ => {}
        }
    }

    /// Builds the score of the chosen rudiment unless that is what is there already. A take
    /// that is recording keeps the score it began with.
    pub(super) fn ensure_rudiment(&mut self) {
        if self.source != Source::Rudiments || self.recording() {
            return;
        }
        let r = self.rudiment();
        let another = self.rud.built.is_none_or(|b| b.number != r.number);
        if another {
            // The tempo of the rudiment that goes is kept before the next one's takes its place,
            // which comes first: a timed pass is as long as the tempo says.
            self.remember_tempo();
            self.practice.tempo = PracticeTempo::Bpm(self.cfg.rudiment_bpm.get(&r.number).copied().unwrap_or(r.default_bpm() as f32));
        }
        let params = BuiltRudiment { number: r.number, repeats: self.rudiment_bars(), lead: self.rudiment_lead() };
        if self.rud.built == Some(params) && self.practice.score.is_some() {
            return;
        }
        let score = r.build(params.repeats, params.lead);
        self.practice.range_from = 0;
        self.practice.range_to = score.measures().len() - 1;
        self.practice.score = Some(score);
        self.practice.score_path = None;
        self.practice.take = None; // it was played on the old score
        self.score_gen += 1;
        self.rud.built = Some(params);
        if another {
            self.view.status = format!("Rudiment {}: {} — {}", r.number, r.name, r.sticking());
        }
    }

    /// Keeps the tempo of the rudiment in the settings, so it comes back next time; nothing is
    /// stored for a rudiment that is still at its starting tempo.
    pub(super) fn remember_tempo(&mut self) {
        let (Source::Rudiments, Some(BuiltRudiment { number, .. })) = (self.source, self.rud.built) else { return };
        let Some(r) = rudiments::by_number(number) else { return };
        let bpm = self.practice.tempo.value().round();
        match self.cfg.rudiment_bpm.get(&number) {
            Some(stored) if *stored == bpm => {}
            None if bpm == r.default_bpm() as f32 => {}
            _ => {
                self.cfg.rudiment_bpm.insert(number, bpm);
            }
        }
    }

    /// The rudiments the list offers (and the buttons step through).
    fn listed_rudiments(&self) -> Vec<&'static Rudiment> {
        rudiments::all().iter().filter(|r| !self.cfg.rudiment_nard_only || r.nard).collect()
    }

    pub(super) fn select_rudiment(&mut self, number: u8) {
        if rudiments::by_number(number).is_none() || number == self.cfg.rudiment {
            return;
        }
        self.cfg.rudiment = number;
        self.rud.lead = None;
        self.ensure_rudiment();
    }

    /// Moves `steps` rudiments on in the list (backwards if negative), stopping at its ends.
    pub(super) fn step_rudiment(&mut self, steps: i32) {
        let list = self.listed_rudiments();
        if list.is_empty() {
            return;
        }
        let current = self.cfg.rudiment;
        let at = match list.iter().position(|r| r.number == current) {
            Some(i) => i as i32 + steps,
            // The current one is not listed (the list is cut down to the NARD 26): start from where it would be.
            None => list.partition_point(|r| r.number < current) as i32 + steps - i32::from(steps > 0),
        };
        if let Some(r) = list.get(at.clamp(0, list.len() as i32 - 1) as usize) {
            self.select_rudiment(r.number);
        }
    }

    pub(super) fn step_repeats(&mut self, steps: i32) {
        // Counting repetitions by hand (a controller's knob) leaves the timed pass.
        let n = (self.rudiment_bars() as i32 + steps).clamp(1, MAX_REPEATS as i32) as usize;
        self.cfg.rudiment_timed = false;
        self.cfg.rudiment_repeats = n;
        self.ensure_rudiment();
    }

    pub(super) fn step_lead(&mut self, steps: i32) {
        let at = Lead::ALL.iter().position(|l| *l == self.rudiment_lead()).unwrap_or(0) as i32;
        let n = Lead::ALL.len() as i32;
        self.rud.lead = Some(Lead::ALL[(at + steps).rem_euclid(n) as usize]);
        self.ensure_rudiment();
    }

    pub(super) fn reset_rudiment_tempo(&mut self) {
        self.practice.tempo = PracticeTempo::Bpm(self.rudiment().default_bpm() as f32);
        self.view.status = format!("Tempo {}", self.practice.tempo.text());
    }

    /// Called when a take of the rudiment was clean: remembers the tempo if it is the best so
    /// far, and with the ladder on, goes on to a faster one. Returns what to tell the user.
    pub(super) fn note_clean_rudiment(&mut self, bpm: f64) -> String {
        let number = self.cfg.rudiment;
        let bpm = bpm.round() as f32;
        let best = self.progress.best_bpm.entry(number).or_insert(0.0);
        let new_best = bpm > *best;
        if new_best {
            *best = bpm;
            if let Err(e) = self.progress.save(&self.paths) {
                self.view.error = Some(format!("Your best tempo could not be saved: {e}"));
            }
        }
        let mut message = format!("Clean take at {bpm:.0} BPM");
        if new_best {
            message.push_str(": a new best for this rudiment");
        }
        if self.cfg.rudiment_ladder && self.practice.tempo.value().round() <= bpm {
            self.practice.tempo = self.practice.tempo.with_value(bpm + LADDER_STEP);
            message.push_str(&format!(" · up to {}", self.practice.tempo.text()));
        }
        message
    }

    pub(super) fn rudiments_tab(&mut self, ui: &mut egui::Ui) {
        let running = self.recording();
        let picked = ui
            .scope(|ui| {
                widgets::roomy(ui);
                self.rudiment_picker(ui, running)
            })
            .inner;
        self.apply_picked(picked);
        let Some(score) = self.practice.score.as_ref() else { return };
        let n_measures = score.measures().len();
        let part = score.part_name.clone();
        let r = self.rudiment();

        ui.horizontal_wrapped(|ui| {
            ui.heading(format!("{}. {}", r.number, r.name));
            ui.label(RichText::new(part).weak());
        });
        widgets::hint(ui, r.about);
        ui.horizontal_wrapped(|ui| {
            widgets::hint(ui, "Sticking");
            ui.label(RichText::new(r.sticking_led(self.rudiment_lead())).monospace().strong());
            widgets::hint(ui, "(flams and drags: the small letter is the grace note)");
            if let Some(best) = self.progress.best_bpm.get(&r.number) {
                ui.label(RichText::new(format!("· best clean tempo {best:.0} BPM")).color(theme::GREEN));
            }
            ui.add_enabled_ui(!running, |ui| {
                if ui.small_button("Starting tempo").on_hover_text("Go back to the tempo this rudiment starts at").clicked() {
                    self.reset_rudiment_tempo();
                }
                ui.checkbox(&mut self.cfg.rudiment_ladder, "ladder").on_hover_text(format!(
                    "After a clean take ({CLEAN_TAKE:.0} or better, the whole thing played) the tempo goes up by {LADDER_STEP:.0} BPM, so you climb as long as you play it cleanly"
                ));
            });
        });
        ui.scope(|ui| {
            widgets::roomy(ui);
            self.transport_row(ui, running, n_measures, None);
            self.control_deck(ui, running, None);
        });
        // The deck may have changed the repetitions or the hand.
        self.ensure_rudiment();
        let n_measures = self.practice.score.as_ref().map_or(n_measures, |s| s.measures().len());
        self.score_body(ui, running, n_measures);
    }

    /// Draws the choice of the rudiment and returns what was asked; nothing is changed here,
    /// `apply_picked` does that.
    fn rudiment_picker(&mut self, ui: &mut egui::Ui, running: bool) -> Picked {
        let mut chosen: Option<u8> = None;
        let mut steps = 0;
        ui.add_enabled_ui(!running, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Prev").on_hover_text("The previous rudiment").clicked() {
                    steps = -1;
                }
                let current = self.rudiment();
                let title = format!("{}. {}", current.number, current.name);
                ui.menu_button(RichText::new(title).strong(), |ui| {
                    ui.set_min_width(340.0);
                    chosen = self.rudiment_list(ui);
                });
                if ui.button("Next").on_hover_text("The next rudiment").clicked() {
                    steps = 1;
                }
            });
        });
        Picked { chosen, steps }
    }

    /// Does what the picker asked and builds the score again if anything it depends on changed.
    fn apply_picked(&mut self, picked: Picked) {
        let Picked { chosen, steps } = picked;
        if let Some(n) = chosen {
            self.select_rudiment(n);
        }
        if steps != 0 {
            self.step_rudiment(steps);
        }
        self.ensure_rudiment();
    }

    /// The group of the control deck that says what one pass of a rudiment is: how many times the
    /// pattern is played in it and which hand starts. `ensure_rudiment` is called after the deck.
    pub(super) fn rudiment_group(&mut self, ui: &mut egui::Ui, rows: egui::Grid, running: bool) {
        let (r, bpm) = (self.rudiment(), f64::from(self.practice.tempo.value()));
        let bars = self.rudiment_bars();
        ui.label(RichText::new(format!("Rudiment · {bars}× = {}", widgets::clock(r.seconds_of(bars, bpm)))).small().strong())
            .on_hover_text("Repetitions in one pass, and how long that is at this tempo (the count-in not counted)");
        ui.add_enabled_ui(!running, |ui| {
            rows.show(ui, |ui| {
                // The caption is a button that says how the length of a pass is set, and changes it.
                let timed = self.cfg.rudiment_timed;
                let (name, other) = if timed { ("time", "a number of repetitions") } else { ("repeats", "a time") };
                // Of one width whatever it reads, so that the slider stays where it is.
                let size = egui::vec2(TOGGLE_WIDTH, ui.spacing().interact_size.y);
                let toggled = ui
                    .scope(|ui| {
                        ui.spacing_mut().button_padding.x = 2.0;
                        ui.add_sized(size, egui::Button::new(name))
                            .on_hover_text(format!("Click to set the length of a pass by {other} instead"))
                            .clicked()
                    })
                    .inner;
                if timed {
                    widgets::Slider::new("", &mut self.cfg.rudiment_seconds, MIN_SECONDS..=MAX_SECONDS)
                        .step(15.0)
                        .clock()
                        .show(ui)
                        .on_hover_text("About how long one pass lasts: as many whole repetitions as come nearest at the tempo");
                } else {
                    widgets::Slider::new("", &mut self.cfg.rudiment_repeats, 1..=MAX_REPEATS)
                        .suffix("×")
                        .show(ui)
                        .on_hover_text("How many times the pattern is played in one pass, one bar each");
                }
                // After the slider, so that this frame is drawn one way from start to end.
                self.cfg.rudiment_timed ^= toggled;
                ui.end_row();
                ui.label("start with");
                ui.end_row();
            });
            // A buzz roll is one held note: it names no hand.
            let buzz = self.rudiment().cell().strokes.iter().all(|s| s.buzz);
            ui.add_enabled_ui(!buzz, |ui| {
                ui.horizontal(|ui| {
                    let mut lead = self.rudiment_lead();
                    for (l, name) in [(Lead::Right, "Right"), (Lead::Left, "Left"), (Lead::Alternate, "Alternate")] {
                        if ui.selectable_value(&mut lead, l, name).changed() {
                            self.rud.lead = Some(lead);
                        }
                    }
                });
            });
        });
    }

    /// The menu of all rudiments by family, with a search box; returns the one clicked.
    fn rudiment_list(&mut self, ui: &mut egui::Ui) -> Option<u8> {
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label("Search");
            ui.add(egui::TextEdit::singleline(&mut self.rud.filter).desired_width(180.0));
        });
        ui.checkbox(&mut self.cfg.rudiment_nard_only, "Only the original 26 (NARD)");
        widgets::hint(ui, "* = one of the original NARD Standard 26");
        let current = self.cfg.rudiment;
        egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
            for family in Family::ALL {
                let items: Vec<&Rudiment> =
                    self.listed_rudiments().into_iter().filter(|r| r.family == family && r.matches(&self.rud.filter)).collect();
                if items.is_empty() {
                    continue;
                }
                ui.label(RichText::new(family.label()).strong());
                for r in items {
                    let mut label = format!("{:>2}  {}{}", r.number, r.name, if r.nard { " *" } else { "" });
                    if let Some(best) = self.progress.best_bpm.get(&r.number) {
                        label.push_str(&format!("   ·  best {best:.0} BPM"));
                    }
                    if ui.selectable_label(r.number == current, label).on_hover_text(r.about).clicked() {
                        chosen = Some(r.number);
                        ui.close_menu();
                    }
                }
            }
        });
        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::practice_tempo::BPM_RANGE;

    fn app() -> DrumApp {
        DrumApp::with_config(Config::default())
    }

    /// An app that has the Rudiments tab open.
    fn on_rudiments() -> DrumApp {
        let mut app = app();
        app.view.tab = Tab::Rudiments;
        app.sync_source();
        app
    }

    fn sample() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("basic_rock_beat.musicxml")
    }

    #[test]
    fn opening_the_tab_builds_the_chosen_rudiment_at_its_own_tempo() {
        let mut app = app();
        app.cfg.rudiment = 16;
        app.view.tab = Tab::Rudiments;
        app.sync_source();
        let score = app.practice.score.as_ref().expect("the rudiment is the score");
        assert_eq!(score.title, "Single paradiddle");
        assert_eq!(score.measures().len(), app.cfg.rudiment_repeats);
        assert_eq!((app.practice.range_from, app.practice.range_to), (0, app.cfg.rudiment_repeats - 1), "the whole thing is practised");
        assert_eq!(app.practice.tempo.value(), 90.0, "the tempo is in BPM, starting where the rudiment suggests");
        let plan = app.plan_run(false).unwrap();
        assert!((plan.bpm - 90.0).abs() < 1e-9, "the practice tempo in percent is the BPM: {}", plan.bpm);
        assert!(app.cfg.rudiment_bpm.is_empty(), "a tempo that was not changed is not stored");
    }

    #[test]
    fn repeats_lead_and_rudiment_rebuild_the_score() {
        let mut app = on_rudiments();
        app.select_rudiment(7); // five stroke roll: alternate leads by default
        assert_eq!(app.rudiment_lead(), Lead::Alternate);
        let notes = |app: &DrumApp| app.practice.score.as_ref().unwrap().notes().len();
        assert_eq!(notes(&app), 5 * app.cfg.rudiment_repeats);
        app.step_repeats(2);
        assert_eq!(app.practice.score.as_ref().unwrap().measures().len(), app.cfg.rudiment_repeats);
        assert_eq!(app.practice.range_to, app.cfg.rudiment_repeats - 1);
        let gen = app.score_gen;
        app.step_lead(1); // alternate -> right
        assert_eq!(app.rudiment_lead(), Lead::Right);
        assert!(app.score_gen > gen, "Listen is told that the score changed");
        // Another rudiment goes back to its own lead.
        app.select_rudiment(16);
        assert_eq!(app.rudiment_lead(), Lead::Right);
        assert_eq!(app.practice.score.as_ref().unwrap().title, "Single paradiddle");
        // Repeats stay within their limits.
        app.step_repeats(-1000);
        assert_eq!(app.cfg.rudiment_repeats, 1);
        app.step_repeats(1000);
        assert_eq!(app.cfg.rudiment_repeats, MAX_REPEATS);
    }

    #[test]
    fn stepping_through_the_list_stops_at_the_ends_and_follows_the_nard_filter() {
        let mut app = on_rudiments();
        app.step_rudiment(-1);
        assert_eq!(app.cfg.rudiment, 1);
        app.step_rudiment(3);
        assert_eq!(app.cfg.rudiment, 4);
        app.step_rudiment(1000);
        assert_eq!(app.cfg.rudiment, 40);
        // With only the original 26 listed, the others are skipped.
        app.cfg.rudiment_nard_only = true;
        app.select_rudiment(2); // not a NARD rudiment
        app.step_rudiment(1);
        assert_eq!(app.cfg.rudiment, 6, "the next listed one after 2 is the double stroke open roll");
        app.select_rudiment(3);
        app.step_rudiment(-1);
        assert_eq!(app.cfg.rudiment, 1, "and the one before 3 is the single stroke roll");
    }

    #[test]
    fn each_tab_keeps_its_own_score_and_tempo() {
        let mut app = app();
        app.open_file(&sample());
        app.practice.tempo = PracticeTempo::Bpm(80.0);
        app.practice.range_from = 1;
        assert!(app.view.tab == Tab::Score && app.source == Source::Score);

        app.view.tab = Tab::Rudiments;
        app.sync_source();
        assert!(app.source == Source::Rudiments);
        assert_eq!(app.practice.score.as_ref().unwrap().title, "Single stroke roll");
        assert!(app.has_main_score(), "the file is still there, parked");

        app.view.tab = Tab::Score;
        app.sync_source();
        assert!(app.source == Source::Score);
        assert_eq!(app.practice.score.as_ref().unwrap().title, "Basic Rock Beat", "the file is back with its own settings");
        assert_eq!((app.practice.tempo.value(), app.practice.range_from), (80.0, 1));

        // Opening a file from the Rudiments tab goes to the Score tab and does not touch the rudiment.
        app.view.tab = Tab::Rudiments;
        app.sync_source();
        app.open_file(&sample());
        assert!(app.view.tab == Tab::Score && app.source == Source::Score);
        assert_eq!(app.parked.score.as_ref().unwrap().title, "Single stroke roll");
    }

    #[test]
    fn the_file_is_found_for_reload_from_either_tab() {
        let mut app = app();
        assert!(app.main_path().is_none());
        app.open_file(&sample());
        let path = app.main_path().expect("loaded");
        app.view.tab = Tab::Rudiments;
        app.sync_source();
        assert!(app.practice.score_path.is_none(), "the rudiment has no file");
        assert_eq!(app.main_path(), Some(path));
    }

    #[test]
    fn a_change_of_the_rudiment_is_noticed_by_listen() {
        let mut app = on_rudiments();
        let before = app.listen_signature().unwrap();
        app.select_rudiment(16);
        assert_ne!(app.listen_signature().unwrap(), before);
        let sig = app.listen_signature().unwrap();
        app.step_lead(1);
        assert_ne!(app.listen_signature().unwrap(), sig, "also when only the lead changed");
    }

    #[test]
    fn the_picker_only_asks_and_apply_picked_changes_and_rebuilds_once() {
        let mut app = on_rudiments();
        let before = (app.cfg.rudiment_repeats, app.cfg.rudiment, app.practice.score.as_ref().map(|s| s.measures().len()));
        // Drawing the tab with no input changes nothing.
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.rudiments_tab(ui));
            });
        }
        assert_eq!(before, (app.cfg.rudiment_repeats, app.cfg.rudiment, app.practice.score.as_ref().map(|s| s.measures().len())));

        // What the picker asked for is applied in one place, and the score is built for it.
        app.cfg.rudiment_repeats = 3;
        app.apply_picked(Picked { chosen: Some(16), steps: 0 });
        assert_eq!((app.cfg.rudiment, app.cfg.rudiment_repeats), (16, 3));
        assert_eq!(app.practice.score.as_ref().map(|s| s.measures().len()), Some(3), "one bar for each repetition");
    }

    #[test]
    fn a_timed_pass_has_the_repetitions_that_fit_the_tempo() {
        let mut app = on_rudiments();
        app.select_rudiment(20); // 2 beats to a repetition
        app.cfg.rudiment_timed = true;
        app.cfg.rudiment_seconds = 60;
        let bars = |app: &mut DrumApp| {
            app.ensure_rudiment();
            app.practice.score.as_ref().unwrap().measures().len()
        };
        app.practice.tempo = PracticeTempo::Bpm(120.0);
        assert_eq!(bars(&mut app), 60);
        app.practice.tempo = PracticeTempo::Bpm(90.0);
        assert_eq!(bars(&mut app), 45);
        assert_eq!(app.practice.range_to, 44, "the whole of it is practised");
        // Another rudiment is measured at its own tempo, not at the one left behind.
        app.select_rudiment(16);
        let r = app.rudiment();
        assert_eq!(bars(&mut app), r.repeats_for(60, r.default_bpm()));
        // Counting by hand leaves the timed pass.
        app.step_repeats(1);
        assert!(!app.cfg.rudiment_timed);
        assert_eq!(bars(&mut app), MAX_REPEATS.min(app.cfg.rudiment_repeats));
    }

    #[test]
    fn the_tempo_is_remembered_per_rudiment() {
        let mut app = on_rudiments();
        app.select_rudiment(16);
        app.practice.tempo = PracticeTempo::Bpm(104.0);
        app.remember_tempo();
        assert_eq!(app.cfg.rudiment_bpm.get(&16), Some(&104.0));
        app.select_rudiment(24);
        app.sync_source();
        assert_eq!(app.practice.tempo.value(), 90.0, "the other rudiment starts at its own tempo");
        assert!(!app.cfg.rudiment_bpm.contains_key(&24));
        app.select_rudiment(16);
        assert_eq!(app.practice.tempo.value(), 104.0, "and the first comes back at the tempo it was left at");
        // Back at the starting tempo, the stored one is replaced, not kept.
        app.reset_rudiment_tempo();
        app.remember_tempo();
        assert_eq!(app.cfg.rudiment_bpm.get(&16), Some(&90.0));
    }

    #[test]
    fn a_clean_take_sets_the_best_tempo_and_the_ladder_climbs() {
        let mut app = on_rudiments();
        app.select_rudiment(16);
        app.practice.tempo = PracticeTempo::Bpm(90.0);
        app.view.status.clear();
        let message = app.note_clean_rudiment(90.0);
        assert_eq!(app.progress.best_bpm.get(&16), Some(&90.0));
        assert!(message.contains("new best"), "{message}");
        assert_eq!(app.practice.tempo.value(), 90.0, "the ladder is off");
        app.cfg.rudiment_ladder = true;
        app.note_clean_rudiment(85.0);
        assert_eq!(app.progress.best_bpm.get(&16), Some(&90.0), "a slower clean take is not a best");
        assert_eq!(app.practice.tempo.value(), 90.0, "and the ladder does not step down or sideways from a slower tempo");
        app.note_clean_rudiment(90.0);
        assert_eq!(app.practice.tempo.value(), 95.0, "the ladder goes up by 5 BPM");
        app.practice.tempo = PracticeTempo::Bpm(238.0);
        app.note_clean_rudiment(238.0);
        assert_eq!(app.practice.tempo.value(), BPM_RANGE.1);
    }

    #[test]
    fn a_closed_roll_can_be_recorded_like_any_rudiment() {
        let mut app = on_rudiments();
        app.select_rudiment(4);
        app.start_take();
        assert!(app.practice.take.is_some(), "a take is running: {}", app.view.status);
    }

    #[test]
    fn a_rudiments_tempo_is_in_bpm_whatever_tempo_its_score_is_written_at() {
        let mut app = DrumApp::with_config(Config::default());
        app.view.tab = Tab::Rudiments;
        app.sync_source();
        app.practice.tempo = PracticeTempo::Bpm(90.0);
        let plan = app.plan_run(false).unwrap();
        assert!((plan.scale - 90.0 / rudiments::BASE_BPM).abs() < 1e-9, "{}", plan.scale);
        // Written at 120 instead, the same 90 BPM is a factor of 0.75: nothing depends on the base being 100.
        app.practice.score.as_mut().unwrap().tempo = crate::score::TempoMap::constant(120.0);
        let plan = app.plan_run(false).unwrap();
        assert!((plan.scale - 0.75).abs() < 1e-9, "{}", plan.scale);
        assert!((app.practice_scale() - 0.75).abs() < 1e-9);
        // A score is a percentage of what is written, whatever that is.
        app.view.tab = Tab::Score;
        app.sync_source();
        assert_eq!(app.practice.tempo, PracticeTempo::Percent(100.0));
    }

    #[test]
    fn a_take_of_a_rudiment_is_graded_with_hands_and_remembers_what_it_was() {
        use crate::analysis::Hit;
        use crate::drums::Lane;
        let mut app = on_rudiments();
        app.select_rudiment(16);
        app.cfg.rudiment_repeats = 4;
        app.cfg.rudiments.count_in_bars = 0;
        app.ensure_rudiment();
        // Play it perfectly on the snare, the left hand a little softer (silently: no click).
        app.cfg.click_audio = false;
        app.cfg.click_midi = false;
        app.start_take();
        let take = app.practice.take.as_mut().expect("recording");
        assert!(take.window() == crate::analysis::Window::Adaptive && take.label() == "Single paradiddle ×4", "{}", take.label());
        let hits: Vec<Hit> = take
            .expected()
            .iter()
            .map(|e| Hit { t: e.t, note: 38, velocity: if e.hand == Some(crate::score::Hand::Left) { 70 } else { 90 }, lane: Lane::Snare })
            .collect();
        take.set_hits(hits);
        app.stop_take(crate::app::take::StopReason::Completed);
        let take = app.practice.take.as_ref().unwrap();
        assert_eq!(take.report().perfect, 32, "four bars of eight strokes");
        assert_eq!(take.report().hands.len(), 2);
        assert!(app.progress.best_bpm.contains_key(&16), "a perfect take is a clean one");
        assert_eq!(app.history.takes.len(), 1);
        assert_eq!(app.history.takes[0].range, "Single paradiddle ×4");
    }

    #[test]
    fn the_tab_draws_for_every_rudiment() {
        let ctx = egui::Context::default();
        let mut app = on_rudiments();
        for n in 1..=40u8 {
            app.select_rudiment(n);
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.rudiments_tab(ui));
            });
        }
        // And on the Home tab with the new button.
        app.view.tab = Tab::Home;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| app.welcome_panel(ui));
        });
    }
}
