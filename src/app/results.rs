//! The Results tab: the takes of the session, the report of the chosen one with its pictures, and the exports.

use std::collections::BTreeSet;

use egui::{Color32, RichText};

use crate::analysis::Grade;
use crate::html_export::{self, TakePage};
use crate::render::{self, LayoutOpts, PlayedNote, ScoreView};
use crate::score::Score;
use crate::theme;
use crate::widgets;

use super::history::{self, History, PastTake};
use super::svg;
use super::take::Take;
use super::DrumApp;

pub(super) fn grade_letter_color(overall: f64) -> Color32 {
    if overall >= 90.0 {
        theme::GREEN
    } else if overall >= 75.0 {
        theme::LIGHT_GREEN
    } else if overall >= 60.0 {
        theme::AMBER
    } else {
        theme::RED
    }
}

pub(super) fn histogram(ui: &mut egui::Ui, dts: &[f64], window_ms: f64) {
    let bins = 21usize;
    let half = window_ms.max(20.0);
    let bw = 2.0 * half / bins as f64;
    let mut counts = vec![0usize; bins];
    for d in dts {
        let i = ((d + half) / bw).floor();
        if i >= 0.0 && (i as usize) < bins {
            counts[i as usize] += 1;
        }
    }
    let max = counts.iter().copied().max().unwrap_or(0).max(1);
    let size = egui::vec2(ui.available_width().min(640.0), 120.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter_at(rect);
    let weak = ui.visuals().weak_text_color();
    let plot = rect.shrink2(egui::vec2(4.0, 16.0));
    let col_w = plot.width() / bins as f32;
    for (i, c) in counts.iter().enumerate() {
        let center = -half + (i as f64 + 0.5) * bw;
        let h = plot.height() * *c as f32 / max as f32;
        let x0 = plot.left() + i as f32 * col_w;
        let r = egui::Rect::from_min_max(egui::pos2(x0 + 1.0, plot.bottom() - h), egui::pos2(x0 + col_w - 1.0, plot.bottom()));
        let color = if center.abs() <= 20.0 {
            theme::GREEN
        } else if center.abs() <= 45.0 {
            theme::LIGHT_GREEN
        } else {
            theme::AMBER
        };
        p.rect_filled(r, 2.0, color);
    }
    let mid = plot.center().x;
    p.line_segment([egui::pos2(mid, plot.top()), egui::pos2(mid, plot.bottom())], egui::Stroke::new(1.0_f32, weak));
    let f = egui::FontId::proportional(10.0);
    p.text(egui::pos2(plot.left(), rect.bottom()), egui::Align2::LEFT_BOTTOM, format!("early −{half:.0} ms"), f.clone(), weak);
    p.text(egui::pos2(mid, rect.bottom()), egui::Align2::CENTER_BOTTOM, "0", f.clone(), weak);
    p.text(egui::pos2(plot.right(), rect.bottom()), egui::Align2::RIGHT_BOTTOM, format!("late +{half:.0} ms"), f, weak);
}

/// What a click on the Results tab asked for.
enum TakeOutput {
    /// Write these takes to an HTML page.
    Export(Vec<usize>),
    Delete(Vec<usize>),
    CopyReport,
}

/// The take the Results tab is about: the one recording, else the chosen or newest of the history.
struct Viewed<'a> {
    take: &'a Take,
    score: &'a Score,
    count_in_bars: u32,
    click: bool,
}

impl<'a> From<&'a PastTake> for Viewed<'a> {
    fn from(p: &'a PastTake) -> Viewed<'a> {
        Viewed { take: &p.take, score: &p.score, count_in_bars: p.count_in_bars, click: p.click }
    }
}

/// A box that ticks all of `numbers` or none of them.
fn tick_all(ui: &mut egui::Ui, checked: &mut BTreeSet<usize>, numbers: &[usize], text: impl Into<egui::WidgetText>) {
    let mut all = numbers.iter().all(|n| checked.contains(n));
    if ui.checkbox(&mut all, text).changed() {
        for n in numbers {
            if all {
                checked.insert(*n);
            } else {
                checked.remove(n);
            }
        }
    }
}

/// A button that deletes `numbers` at its second click.
fn delete_button(ui: &mut egui::Ui, armed: &mut Option<Vec<usize>>, numbers: &[usize], asked: &mut Option<TakeOutput>) {
    let sure = armed.as_deref() == Some(numbers);
    let text = if sure { RichText::new("Delete?").color(theme::RED) } else { RichText::new("🗑") };
    let hint = if sure { "Click again to delete; there is no undo" } else { "Delete (asks once more)" };
    if ui.add(egui::Button::new(text).small()).on_hover_text(hint).clicked() {
        if sure {
            *asked = Some(TakeOutput::Delete(numbers.to_vec()));
            *armed = None;
        } else {
            *armed = Some(numbers.to_vec());
        }
    }
}

/// What the rows of the list change and ask.
struct ListState<'a> {
    checked: &'a mut BTreeSet<usize>,
    armed: &'a mut Option<Vec<usize>>,
    asked: &'a mut Option<TakeOutput>,
    clicked: Option<usize>,
}

/// One take in the list: a box to choose it for the export, its figures and its picture.
fn history_row(ui: &mut egui::Ui, state: &mut ListState, past: &PastTake, name: &str, shown: bool, window_ms: f64) {
    let (number, r) = (past.take.number(), past.take.report());
    let mut pick = false;
    ui.horizontal(|ui| {
        tick_all(ui, state.checked, &[number], "");
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                pick |= ui.selectable_label(shown, name).clicked();
                ui.label(RichText::new(format!("{:.0} {}", r.overall, r.letter())).color(grade_letter_color(r.overall)).strong());
                ui.label(RichText::new(format!("{} · {:.0} BPM", past.range, past.bpm)).small().weak());
                delete_button(ui, state.armed, &[number], state.asked);
            });
            let figures = format!("{:+.0} ± {:.0} ms · {} missed · {} extra", r.mean_dt_ms, r.std_dt_ms, r.missed, r.extra);
            pick |= history::strip(ui, &history::marks(&past.take, &past.score), window_ms).on_hover_text(figures).clicked();
        });
    });
    if pick {
        state.clicked = Some(number);
    }
}

/// A heading that folds what is under it away: a box that ticks all of `numbers`, the name, and
/// for a recording a button that deletes it.
fn fold(
    ui: &mut egui::Ui,
    state: &mut ListState,
    id: impl std::hash::Hash,
    numbers: &[usize],
    title: RichText,
    deletable: bool,
    body: impl FnOnce(&mut egui::Ui, &mut ListState),
) {
    let id = ui.make_persistent_id(id);
    egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
        .show_header(ui, |ui| {
            tick_all(ui, state.checked, numbers, title);
            if deletable {
                delete_button(ui, state.armed, numbers, state.asked);
            }
        })
        .body_unindented(|ui| body(ui, state));
}

/// The list of the takes of the session beside the report: by exercise, the passes of one recording
/// framed together.
fn history_list(ui: &mut egui::Ui, history: &History, state: &mut ListState, shown: Option<usize>, window_ms: f64) {
    ui.heading("History");
    ui.horizontal(|ui| {
        let n = state.checked.len();
        let text = match n {
            0 => "📤 Export selected…".to_string(),
            1 => "📤 Export 1 take…".to_string(),
            n => format!("📤 Export {n} takes…"),
        };
        if ui.add_enabled(n > 0, egui::Button::new(text)).on_hover_text("The ticked takes as one HTML page with pictures").clicked() {
            *state.asked = Some(TakeOutput::Export(state.checked.iter().copied().collect()));
        }
        let all: Vec<usize> = history.takes.iter().map(|t| t.take.number()).collect();
        tick_all(ui, state.checked, &all, "all");
    });
    ui.separator();
    egui::ScrollArea::vertical().id_salt("history").auto_shrink([false, false]).show(ui, |ui| {
        for (title, runs) in history::groups(&history.takes) {
            let numbers: Vec<usize> = runs.iter().flatten().map(|t| t.take.number()).collect();
            fold(ui, state, ("exercise", title), &numbers, RichText::new(title).strong(), false, |ui, state| {
                for passes in &runs {
                    let run = passes[0].run;
                    let rows = |ui: &mut egui::Ui, state: &mut ListState| {
                        for past in passes {
                            let name = match history.pass_of(past) {
                                Some(pass) => format!("Take {pass}"),
                                None => html_export::take_name(run, None),
                            };
                            history_row(ui, state, past, &name, shown == Some(past.take.number()), window_ms);
                        }
                    };
                    if history.pass_of(passes[0]).is_some() {
                        ui.group(|ui| {
                            let mean = passes.iter().map(|p| p.take.report().overall).sum::<f64>() / passes.len() as f64;
                            let numbers: Vec<usize> = passes.iter().map(|t| t.take.number()).collect();
                            let count = if passes.len() == 1 { "1 pass".to_string() } else { format!("{} passes", passes.len()) };
                            let name = RichText::new(format!("Recording {run} · {count} · mean {mean:.0}"));
                            fold(ui, state, ("recording", run), &numbers, name, true, rows);
                        });
                    } else {
                        rows(ui, state);
                    }
                }
            });
            ui.add_space(8.0);
        }
    });
}

impl DrumApp {
    fn viewed(&self) -> Option<Viewed<'_>> {
        let current = self.practice.take.as_ref().zip(self.practice.score.as_ref());
        let past = self.history.viewed().filter(|_| !self.take_running());
        match past {
            Some(p) => Some(p.into()),
            None => current.map(|(take, score)| Viewed { take, score, count_in_bars: self.opts().count_in_bars, click: self.opts().click }),
        }
    }

    pub(super) fn results_tab(&mut self, ui: &mut egui::Ui) {
        let mut asked: Option<TakeOutput> = None;
        let mut chosen: Option<usize> = None;
        let window_ms = self.cfg.tol.window_ms;
        let opts = self.opts().clone();
        // The cache is taken out while the take it draws is borrowed, and put back at the end.
        let mut cache = std::mem::take(&mut self.history.cache);
        let mut checked = std::mem::take(&mut self.history.checked);
        let mut armed = self.history.armed.take();
        if !self.history.takes.is_empty() {
            let shown = self.viewed().map(|v| v.take.number());
            egui::SidePanel::left("history_side").resizable(true).default_width(300.0).width_range(260.0..=460.0).show_inside(ui, |ui| {
                let mut state = ListState { checked: &mut checked, armed: &mut armed, asked: &mut asked, clicked: None };
                history_list(ui, &self.history, &mut state, shown, window_ms);
                chosen = state.clicked;
            });
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let Some(Viewed { take, score, .. }) = self.viewed() else {
                ui.label("Record a take on the Score or Rudiments tab to see the analysis here.");
                return;
            };
            let r = &take.report();
            if r.evaluated == 0 {
                ui.label("No notes have been graded yet.");
                return;
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new(r.letter()).size(48.0).strong().color(grade_letter_color(r.overall)));
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("{:.1} / 100", r.overall)).size(24.0).strong());
                    let progress = if take.is_running() { " (in progress)" } else { "" };
                    ui.label(format!("{}{progress} · {}", self.take_name(take.number()), take.label()));
                });
            });
            // Right under the rating: a click only says what is asked; it is done once the take is no longer borrowed.
            ui.horizontal(|ui| {
                if ui
                    .button("📤 Export take…")
                    .on_hover_text("This take as an HTML page with pictures, its settings and every note; a CSV is inside")
                    .clicked()
                {
                    asked = Some(TakeOutput::Export(vec![take.number()]));
                }
                if ui.button("📋 Copy report").on_hover_text("The same text, to paste somewhere").clicked() {
                    asked = Some(TakeOutput::CopyReport);
                }
            });
            ui.add_space(8.0);
            ui.heading("How it went");
            ui.label(RichText::new("One row for each instrument, along the time of the take. A dot is a note that was hit (above the line: early, below: late), a cross a missed note, a diamond an extra hit.").small().weak());
            let marks = history::marks(take, score);
            history::timeline(ui, &marks, &take.bar_starts(score), window_ms);

            ui.add_space(8.0);
            egui::CollapsingHeader::new("On the score").default_open(true).show(ui, |ui| {
                let shown = take.shown(score);
                let played: &[PlayedNote] = &shown.played;
                let grades: &[Option<Grade>] = &shown.grades;
                let view = ScoreView {
                    score,
                    score_gen: take.number() as u32,
                    grades,
                    played,
                    playhead_q: None,
                    range: take.measures(),
                    zoom: opts.zoom,
                    follow: false,
                    layout: LayoutOpts { bars_per_row: 0, align_bar: 0, break_at_pause: opts.break_at_pause, only: Some(take.measures()) },
                };
                render::show(ui, &view, &mut cache);
            });

            ui.add_space(8.0);
            egui::Grid::new("metrics").num_columns(2).striped(true).show(ui, |ui| {
                let mut row = |k: &str, v: String| {
                    ui.label(k);
                    ui.label(RichText::new(v).strong());
                    ui.end_row();
                };
                row("Note accuracy", format!("{:.1}%", r.accuracy * 100.0));
                row("Notes graded", r.evaluated.to_string());
                row("Perfect / Good / OK", format!("{} / {} / {}", r.perfect, r.good, r.ok));
                row("Wrong pad / Missed / Extra", format!("{} / {} / {}", r.wrong_pad, r.missed, r.extra));
                row(
                    "Average offset",
                    format!(
                        "{:+.1} ms ({})",
                        r.mean_dt_ms,
                        if r.mean_dt_ms > 3.0 {
                            "behind the beat"
                        } else if r.mean_dt_ms < -3.0 {
                            "ahead of the beat"
                        } else {
                            "centred"
                        }
                    ),
                );
                row("Average |offset|", format!("{:.1} ms", r.mean_abs_dt_ms));
                row("Consistency (std. dev.)", format!("{:.1} ms", r.std_dt_ms));
                row("Tempo drift", format!("{:+.0} ms/min", r.drift_ms_per_min));
                row("Timing score", format!("{:.0}%", r.timing_score * 100.0));
                row("Dynamics (accents/ghosts)", r.dynamics_score.map(|d| format!("{:.0}%", d * 100.0)).unwrap_or_else(|| "n/a".into()));
            });

            ui.add_space(8.0);
            ui.heading("Feedback");
            for f in &r.feedback {
                ui.label(format!("• {f}"));
            }

            ui.add_space(8.0);
            ui.heading("Timing distribution");
            let dts: Vec<f64> = r.results.iter().filter_map(|x| x.dt.map(|d| d.0)).collect();
            histogram(ui, &dts, self.cfg.tol.window_ms);

            ui.add_space(8.0);
            ui.heading("Per instrument");
            egui::Grid::new("lanes").num_columns(8).striped(true).show(ui, |ui| {
                for h in ["Instrument", "Expected", "Hit", "Missed", "Wrong pad", "Extra", "Offset", "Velocity"] {
                    ui.label(RichText::new(h).strong());
                }
                ui.end_row();
                for (lane, ls) in &r.lanes {
                    ui.label(lane.label());
                    ui.label(ls.expected.to_string());
                    ui.label(ls.hit.to_string());
                    ui.label(ls.missed.to_string());
                    ui.label(ls.wrong_pad.to_string());
                    ui.label(ls.extra.to_string());
                    ui.label(if ls.hit > 0 { format!("{:+.0} ± {:.0} ms", ls.mean_dt_ms, ls.std_dt_ms) } else { "–".into() });
                    ui.label(if ls.hit > 0 { format!("{:.0}", ls.mean_velocity) } else { "–".into() });
                    ui.end_row();
                }
            });

            if !r.hands.is_empty() {
                ui.add_space(8.0);
                ui.heading("Hands");
                egui::Grid::new("hands").num_columns(6).striped(true).show(ui, |ui| {
                    for h in ["Hand", "Rating", "Accuracy", "Strokes hit", "Offset", "Velocity (unaccented)"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (hand, hs) in &r.hands {
                        ui.label(hand.label());
                        let graded = hs.expected > 0;
                        ui.label(if graded { format!("{:.0} {}", hs.score, hs.letter()) } else { "–".into() });
                        ui.label(if graded { format!("{:.0}%", hs.accuracy * 100.0) } else { "–".into() });
                        ui.label(hs.hit.to_string());
                        ui.label(if hs.hit > 0 { format!("{:+.0} ms", hs.mean_dt_ms) } else { "–".into() });
                        ui.label(if hs.plain > 0 { format!("{:.0}", hs.mean_velocity) } else { "–".into() });
                        ui.end_row();
                    }
                });
                widgets::hint(ui, "By the written sticking: the kit cannot tell which hand struck. Extra hits belong to neither.");
            }
        });
        self.history.cache = cache;
        self.history.checked = checked;
        self.history.armed = armed;
        if chosen.is_some() {
            self.history.selected = chosen;
            self.history.armed = None;
        }
        match asked {
            Some(TakeOutput::Export(numbers)) => self.export_takes(&numbers),
            Some(TakeOutput::Delete(numbers)) => self.delete_takes(&numbers),
            Some(TakeOutput::CopyReport) => {
                if let Some(text) = self.take_report() {
                    ui.ctx().copy_text(text);
                    self.view.status = "The report of the take is on the clipboard".into();
                }
            }
            None => {}
        }
    }

    /// The text report of the take on the Results tab: the program, the take, the sound and the grading
    /// settings, then the statistics (`export::take_report_text`).
    pub(super) fn take_report(&self) -> Option<String> {
        Some(self.report_of(self.viewed()?))
    }

    fn report_of(&self, viewed: Viewed<'_>) -> String {
        let Viewed { take, score, count_in_bars, click } = viewed;
        let c = &self.cfg;
        let line = |k: &str, v: String| (k.to_string(), v);
        let onoff = |on: bool| if on { "on" } else { "off" }.to_string();
        let output = match self.audio.info() {
            Some(i) => format!(
                "{} at {} Hz{}",
                i.device,
                i.rate,
                i.latency_ms.map_or(String::new(), |l| format!(", the driver reports {l:.1} ms"))
            ),
            None => "not open".to_string(),
        };
        let latency = if c.latency_ms > 0.0 {
            format!(
                "{:.0} ms{}",
                c.latency_ms,
                if c.latency_is_stale(crate::audio::ENGINE_GENERATION) { " (set with an earlier audio engine)" } else { "" }
            )
        } else {
            "none".to_string()
        };
        let facts = crate::export::ReportFacts {
            sections: vec![
                (
                    "Program".into(),
                    vec![
                        line("Version", crate::version::VERSION.to_string()),
                        line("Build", if cfg!(debug_assertions) { "debug" } else { "release" }.to_string()),
                        line("Written (UTC)", crate::log::timestamp()),
                    ],
                ),
                (
                    "Take".into(),
                    vec![
                        line("Take", self.take_name(take.number())),
                        line("What", take.label().to_string()),
                        line("Measures", take.range_text(score)),
                        line("Tempo", format!("{:.1} BPM", take.bpm(score))),
                        line("Hits recorded", take.hits().len().to_string()),
                        line("Matching window", format!("{:?}", take.window())),
                        line("Count-in bars", count_in_bars.to_string()),
                    ],
                ),
                (
                    "Sound".into(),
                    vec![
                        line("Audio output", output),
                        line("Latency compensation", latency),
                        line("Click through the computer's sound output", onoff(c.click_audio)),
                        line(
                            "Click as a MIDI note",
                            if c.click_midi {
                                format!("on, note {} channel {} to \"{}\"", c.click_note, c.click_channel, c.midi_out_port)
                            } else {
                                "off".into()
                            },
                        ),
                        line("MIDI output delay", format!("{:.0} ms", self.output_delay().as_secs_f64() * 1000.0)),
                        line(
                            "MIDI clock",
                            if c.midi_clock {
                                format!("on, to \"{}\", start {}", c.midi_out_port, c.midi_clock_start.name())
                            } else {
                                "off".into()
                            },
                        ),
                        line("Click switch (K) during the take", onoff(click)),
                    ],
                ),
                (
                    "Grading".into(),
                    vec![
                        line("Perfect within", format!("{:.0} ms", c.tol.perfect_ms)),
                        line("Good within", format!("{:.0} ms", c.tol.good_ms)),
                        line("Hit window", format!("{:.0} ms", c.tol.window_ms)),
                    ],
                ),
            ],
        };
        crate::export::take_report_text(&facts, score, take.expected(), take.hits(), take.report())
    }

    /// The page of the takes with these numbers: passes of one recording together, in the order they
    /// were played. A take that still records can be exported too.
    pub(super) fn takes_page(&self, numbers: &[usize]) -> String {
        let mut chosen: Vec<(Viewed, usize, f64, String)> = self
            .history
            .takes
            .iter()
            .filter(|p| numbers.contains(&p.take.number()))
            .map(|p| (p.into(), p.run, p.bpm, p.range.clone()))
            .collect();
        if chosen.is_empty() {
            chosen.extend(self.viewed().filter(|v| numbers.contains(&v.take.number())).map(|v| {
                let (bpm, range) = (v.take.bpm(v.score), v.take.range_text(v.score));
                (v, self.history.runs, bpm, range)
            }));
        }
        let pages: Vec<TakePage> = chosen
            .into_iter()
            .map(|(v, run, bpm, what)| {
                let (take, score) = (v.take, v.score);
                TakePage {
                    number: take.number(),
                    title: take.label().to_string(),
                    what,
                    bpm,
                    run,
                    pass: match self.history.takes.iter().find(|p| p.take.number() == take.number()) {
                        Some(past) => self.history.pass_of(past),
                        None => None,
                    },
                    report: take.report(),
                    marks: history::marks(take, score),
                    bars: take.bar_starts(score),
                    window_ms: self.cfg.tol.window_ms,
                    score_svg: svg::score_svg(score, take, self.opts().break_at_pause),
                    csv: crate::export::take_csv(score, take.expected(), take.hits(), take.report()),
                    text: self.report_of(v),
                }
            })
            .collect();
        html_export::takes_html(crate::version::VERSION, &crate::log::timestamp(), &pages)
    }

    pub(super) fn export_takes(&mut self, numbers: &[usize]) {
        let name = match numbers {
            [one] => format!("{}.html", self.take_name(*one).to_lowercase().replace(" · ", "_").replace(' ', "_")),
            _ => format!("takes_{}.html", numbers.len()),
        };
        let Some(path) = rfd::FileDialog::new().add_filter("HTML page", &["html"]).set_file_name(name).save_file() else {
            return;
        };
        match std::fs::write(&path, self.takes_page(numbers)) {
            Ok(()) => self.view.status = format!("Saved {}", path.display()),
            Err(e) => self.view.error = Some(format!("Could not save: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::Hit;
    use crate::app::take::StopReason;
    use crate::app::Tab;
    use crate::config::Config;

    /// Records a take of the sample with every note played, but the last `missed`.
    fn record(app: &mut DrumApp, missed: usize) {
        app.start_take();
        let take = app.practice.take.as_mut().expect("recording");
        let hits: Vec<Hit> = take.expected().iter().map(|e| Hit { t: e.t, note: 36, velocity: 90, lane: e.lane }).collect();
        let n = hits.len() - missed;
        take.set_hits(hits[..n].to_vec());
        app.stop_take(StopReason::Completed);
    }

    #[test]
    fn every_take_is_kept_and_can_be_chosen_and_looked_at_after_the_score_changed() {
        let mut app = DrumApp::with_config(Config::default());
        (app.cfg.score.click_volume, app.cfg.score.count_in_bars) = (0.0, 0);
        app.cfg.click_audio = false;
        app.open_file(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("basic_rock_beat.musicxml"));
        record(&mut app, 0);
        record(&mut app, 2);
        assert_eq!(app.history.takes.len(), 2);
        assert_eq!(app.viewed().unwrap().take.number(), 2, "the newest is shown");
        let marks = history::marks(&app.history.takes[1].take, &app.history.takes[1].score);
        assert_eq!(marks.iter().filter(|m| m.grade == Some(Grade::Missed)).count(), 2);
        assert!(marks.windows(2).all(|w| w[0].t <= w[1].t));

        app.history.selected = Some(1);
        app.show_tab(Tab::Rudiments);
        let viewed = app.viewed().unwrap();
        assert_eq!((viewed.take.number(), viewed.score.title.as_str()), (1, "Basic Rock Beat"), "with its own score");
        assert!(app.take_report().is_some_and(|text| text.contains("Basic Rock Beat")));

        // The tab draws with its history, chart and score.
        app.view.tab = Tab::Results;
        let ctx = egui::Context::default();
        for _ in 0..2 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.results_tab(ui));
            });
        }
        app.history.checked.extend([1, 2]);
        let page = app.takes_page(&[1, 2]);
        assert!(page.contains("id=\"take1\"") && page.contains("id=\"take2\""));
        assert!(page.contains("<polygon") && page.contains("<line ") && page.contains(">Score</text>"), "the score is drawn in it");

        app.delete_takes(&[1]);
        assert_eq!(app.viewed().unwrap().take.number(), 2);
        assert_eq!(app.history.checked.iter().collect::<Vec<_>>(), [&2]);
    }

    #[test]
    fn the_passes_of_one_recording_stand_together_under_their_exercise() {
        let mut app = DrumApp::with_config(Config::default());
        (app.cfg.score.click_volume, app.cfg.score.count_in_bars) = (0.0, 0);
        app.cfg.click_audio = false;
        app.open_file(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("basic_rock_beat.musicxml"));
        record(&mut app, 0);
        record(&mut app, 0);
        // Two passes of one recording share its run.
        let run = app.history.takes[1].run;
        record(&mut app, 0);
        app.history.takes[2].run = run;
        let groups = history::groups(&app.history.takes);
        assert_eq!(groups.len(), 1);
        let runs: Vec<Vec<usize>> = groups[0].1.iter().map(|p| p.iter().map(|t| t.take.number()).collect()).collect();
        assert_eq!(runs, [vec![2, 3], vec![1]], "the recording played last first, its passes in order");
    }

    #[test]
    fn the_takes_of_a_recording_count_from_0_again_after_one_of_them_is_deleted() {
        let mut app = DrumApp::with_config(Config::default());
        (app.cfg.score.click_volume, app.cfg.score.count_in_bars) = (0.0, 0);
        app.cfg.click_audio = false;
        app.cfg.score.passes = crate::config::Passes::Count(3);
        app.open_file(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples").join("basic_rock_beat.musicxml"));
        app.start_take();
        for _ in 0..3 {
            let graded = app.practice.run.as_ref().map_or(0, |r| r.finished());
            app.stop_take(StopReason::Completed);
            app.go_on_with_the_run(graded);
        }
        let names = |app: &DrumApp| app.history.takes.iter().map(|t| app.take_name(t.take.number())).collect::<Vec<_>>();
        assert_eq!(names(&app), ["Recording 1 · take 0", "Recording 1 · take 1", "Recording 1 · take 2"]);

        app.delete_takes(&[2]);
        assert_eq!(names(&app), ["Recording 1 · take 0", "Recording 1 · take 1"]);
        app.delete_takes(&[1]);
        assert_eq!(names(&app), ["Recording 1 · take 0"], "what is left of a recording still counts its takes");
        app.delete_takes(&[3]);
        assert!(app.history.takes.is_empty() && app.viewed().is_none(), "the tab that recorded them shows none either");
    }
}
