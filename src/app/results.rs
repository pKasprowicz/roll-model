//! The Results tab: the takes of the session, the report of the chosen one with its pictures, and the exports.

use egui::{Color32, RichText};

use crate::analysis::Grade;
use crate::render::{self, LayoutOpts, PlayedNote, ScoreView};
use crate::score::Score;
use crate::theme;

use super::history::{self, History};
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
    Csv,
    SaveReport,
    CopyReport,
}

/// The take the Results tab is about: the one recording, else the chosen or newest of the history.
struct Viewed<'a> {
    take: &'a Take,
    score: &'a Score,
    count_in_bars: u32,
    click: bool,
}

/// The list of the takes of the session, newest first, each with its picture; returns the one clicked.
fn history_list(ui: &mut egui::Ui, history: &History, shown: Option<usize>, window_ms: f64) -> Option<usize> {
    let mut clicked = None;
    ui.heading("History");
    egui::ScrollArea::vertical().id_salt("history").max_height(190.0).auto_shrink([false, true]).show(ui, |ui| {
        egui::Grid::new("history").num_columns(8).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
            for h in ["Take", "What", "BPM", "Score", "Accuracy", "Timing", "Extra", "How it went"] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for past in history.takes.iter().rev() {
                let (number, r) = (past.take.number(), past.take.report());
                let mut pick = false;
                pick |= ui.selectable_label(shown == Some(number), format!("Take {number}")).clicked();
                let what =
                    if past.range == past.take.label() { past.range.clone() } else { format!("{} · {}", past.take.label(), past.range) };
                ui.label(what);
                ui.label(format!("{:.0}", past.bpm));
                ui.label(RichText::new(format!("{:.0} {}", r.overall, r.letter())).color(grade_letter_color(r.overall)));
                ui.label(format!("{:.0}%", r.accuracy * 100.0));
                ui.label(format!("{:+.0} ± {:.0} ms", r.mean_dt_ms, r.std_dt_ms));
                ui.label(r.extra.to_string());
                pick |= history::strip(ui, &history::marks(&past.take, &past.score), window_ms).clicked();
                ui.end_row();
                if pick {
                    clicked = Some(number);
                }
            }
        });
    });
    clicked
}

impl DrumApp {
    fn viewed(&self) -> Option<Viewed<'_>> {
        let current = self.practice.take.as_ref().zip(self.practice.score.as_ref());
        let past = self.history.viewed().filter(|_| !self.take_running());
        match past {
            Some(p) => Some(Viewed { take: &p.take, score: &p.score, count_in_bars: p.count_in_bars, click: p.click }),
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
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let Some(Viewed { take, score, .. }) = self.viewed() else {
                ui.label("Record a take on the Score or Rudiments tab to see the analysis here.");
                return;
            };
            if !self.history.takes.is_empty() {
                chosen = history_list(ui, &self.history, Some(take.number()), window_ms);
                ui.separator();
            }
            let r = &take.report();
            if r.evaluated == 0 {
                ui.label("No notes have been graded yet.");
                return;
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new(r.letter()).size(48.0).strong().color(grade_letter_color(r.overall)));
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("{:.1} / 100", r.overall)).size(24.0).strong());
                    ui.label(format!("Take {}{} · {}", take.number(), if take.is_running() { " (in progress)" } else { "" }, take.label()));
                });
            });
            // Right under the rating: a click only says what is asked; it is done once the take is no longer borrowed.
            ui.horizontal(|ui| {
                if ui.button("💾 Export take as CSV…").clicked() {
                    asked = Some(TakeOutput::Csv);
                }
                if ui
                    .button("📝 Save report…")
                    .on_hover_text("The statistics of this take, the settings it was made with and every note, as a text file")
                    .clicked()
                {
                    asked = Some(TakeOutput::SaveReport);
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
                    layout: LayoutOpts { bars_per_row: 0, align_bar: 0, break_at_pause: opts.break_at_pause },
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
                egui::Grid::new("hands").num_columns(4).striped(true).show(ui, |ui| {
                    for h in ["Hand", "Strokes hit", "Offset", "Velocity (unaccented)"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (hand, hs) in &r.hands {
                        ui.label(hand.label());
                        ui.label(hs.hit.to_string());
                        ui.label(if hs.hit > 0 { format!("{:+.0} ms", hs.mean_dt_ms) } else { "–".into() });
                        ui.label(if hs.plain > 0 { format!("{:.0}", hs.mean_velocity) } else { "–".into() });
                        ui.end_row();
                    }
                });
            }
        });
        self.history.cache = cache;
        if chosen.is_some() {
            self.history.selected = chosen;
        }
        match asked {
            Some(TakeOutput::Csv) => self.export_csv(),
            Some(TakeOutput::SaveReport) => self.save_report(),
            Some(TakeOutput::CopyReport) => {
                if let Some(text) = self.take_report() {
                    ui.ctx().copy_text(text);
                    self.view.status = "The report of the take is on the clipboard".into();
                }
            }
            None => {}
        }
    }

    pub(super) fn export_csv(&mut self) {
        let Some(Viewed { take, score, .. }) = self.viewed() else { return };
        let Some(path) =
            rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(format!("take_{}.csv", take.number())).save_file()
        else {
            return;
        };
        let s = crate::export::take_csv(score, take.expected(), take.hits(), take.report());
        match std::fs::write(&path, s) {
            Ok(()) => self.view.status = format!("Saved {}", path.display()),
            Err(e) => self.view.error = Some(format!("Could not save: {e}")),
        }
    }

    /// The text report of the take on the Results tab: the program, the take, the sound and the grading
    /// settings, then the statistics (`export::take_report_text`).
    pub(super) fn take_report(&self) -> Option<String> {
        let Viewed { take, score, count_in_bars, click } = self.viewed()?;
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
                        line("Take", take.number().to_string()),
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
        Some(crate::export::take_report_text(&facts, score, take.expected(), take.hits(), take.report()))
    }

    pub(super) fn save_report(&mut self) {
        let Some(text) = self.take_report() else { return };
        let number = self.viewed().map_or(0, |v| v.take.number());
        let Some(path) = rfd::FileDialog::new().add_filter("Text", &["txt"]).set_file_name(format!("take_{number}_report.txt")).save_file()
        else {
            return;
        };
        match std::fs::write(&path, text) {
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
        app.history.discard(1);
        assert_eq!(app.viewed().unwrap().take.number(), 2);
    }
}
