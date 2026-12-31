//! The takes of this session, kept whole so that any of them can be looked at again, and the
//! pictures of how one went: every note and extra hit along the time of the take.

use std::collections::BTreeSet;
use std::rc::Rc;

use egui::{pos2, vec2, Align2, FontId, Rect, Sense, Stroke};

use crate::analysis::Grade;
use crate::drums::Lane;
use crate::html_export::span;
pub(super) use crate::html_export::Mark;
use crate::render::{grade_color, HitStatus, ScoreCache};
use crate::score::Score;
use crate::theme;

use super::take::Take;

/// How many takes are kept; the oldest goes first.
pub(super) const MAX_TAKES: usize = 50;

/// A finished take with what is needed to look at it again, whatever is on the other tabs by then.
pub(super) struct PastTake {
    pub(super) take: Take,
    pub(super) score: Rc<Score>,
    /// The `score_gen` the score was copied at, so that takes of the same score share one copy.
    pub(super) score_gen: u32,
    /// The measures, or the rudiment with its repetitions.
    pub(super) range: String,
    pub(super) bpm: f64,
    pub(super) count_in_bars: u32,
    pub(super) click: bool,
    /// Takes with the same number were recorded one after the other, as passes of one recording.
    pub(super) run: usize,
    /// Whether that recording was asked for more than one pass, so its takes are counted from 0.
    pub(super) multi: bool,
}

#[derive(Default)]
pub(super) struct History {
    pub(super) takes: Vec<PastTake>,
    /// The number of the take chosen on the Results tab; `None` shows the newest.
    pub(super) selected: Option<usize>,
    /// How many takes were started: their numbers.
    pub(super) started: usize,
    /// How many recordings were started: the `run` of their takes.
    pub(super) runs: usize,
    /// The takes ticked on the Results tab, to be exported together.
    pub(super) checked: BTreeSet<usize>,
    /// The takes whose delete button was clicked once; a second click deletes them.
    pub(super) armed: Option<Vec<usize>>,
    /// What the Results tab derived from the score of the take it draws.
    pub(super) cache: ScoreCache,
}

impl History {
    pub(super) fn push(&mut self, take: PastTake) {
        self.takes.push(take);
        if self.takes.len() > MAX_TAKES {
            let gone = self.takes.remove(0);
            self.checked.remove(&gone.take.number());
        }
        self.selected = None;
    }

    /// The copy of the score already kept for `score_gen`, or a new one of `score`.
    pub(super) fn score_copy(&self, score: &Score, score_gen: u32) -> Rc<Score> {
        match self.takes.iter().rev().find(|t| t.score_gen == score_gen) {
            Some(t) => t.score.clone(),
            None => Rc::new(score.clone()),
        }
    }

    pub(super) fn delete(&mut self, numbers: &[usize]) {
        self.takes.retain(|t| !numbers.contains(&t.take.number()));
        self.checked.retain(|n| !numbers.contains(n));
        if self.selected.is_some_and(|n| numbers.contains(&n)) {
            self.selected = None;
        }
        self.armed = None;
    }

    /// The pass a kept take is within its recording, from 0; `None` when that had one pass.
    pub(super) fn pass_of(&self, past: &PastTake) -> Option<usize> {
        let same: Vec<usize> = self.takes.iter().filter(|t| t.run == past.run).map(|t| t.take.number()).collect();
        (past.multi || same.len() > 1).then(|| same.iter().position(|n| *n == past.take.number()).unwrap_or(0))
    }

    /// The take that is looked at: the chosen one, else the newest.
    pub(super) fn viewed(&self) -> Option<&PastTake> {
        self.selected.and_then(|n| self.takes.iter().find(|t| t.take.number() == n)).or_else(|| self.takes.last())
    }
}

/// The passes of one recording, in the order they were played.
pub(super) type Passes<'a> = Vec<&'a PastTake>;

/// The takes by exercise (the score or rudiment), and within it by recording; the exercise and the
/// recording played last come first.
pub(super) fn groups(takes: &[PastTake]) -> Vec<(&str, Vec<Passes<'_>>)> {
    let mut groups: Vec<(&str, Vec<Passes>)> = Vec::new();
    for past in takes.iter().rev() {
        let title = past.take.label();
        let i = groups.iter().position(|(t, _)| *t == title).unwrap_or_else(|| {
            groups.push((title, Vec::new()));
            groups.len() - 1
        });
        let runs = &mut groups[i].1;
        match runs.last_mut().filter(|passes| passes[0].run == past.run) {
            Some(passes) => passes.insert(0, past),
            None => runs.push(vec![past]),
        }
    }
    groups
}

/// What happened in a take, in order of time. Notes not yet due are left out.
pub(super) fn marks(take: &Take, score: &Score) -> Vec<Mark> {
    let report = take.report();
    let mut marks: Vec<Mark> = take
        .expected()
        .iter()
        .zip(&report.results)
        .filter_map(|(e, r)| Some(Mark { t: e.t.0, lane: e.lane, grade: Some(r.outcome.grade()?), dt_ms: r.dt.map(|d| d.0) }))
        .collect();
    let shown = take.shown(score);
    marks.extend(take.hits().iter().zip(&shown.played).filter(|(_, p)| p.status == HitStatus::Extra).map(|(h, _)| Mark {
        t: h.t.0,
        lane: h.lane,
        grade: None,
        dt_ms: None,
    }));
    marks.sort_by(|a, b| a.t.total_cmp(&b.t));
    marks
}

/// Where a mark sits in a row of height `height` around `mid`: early above the line, late below,
/// the whole hit window from the middle to the edge; a missed or extra one sits on the line.
fn y_of(mark: Mark, mid: f32, height: f32, window_ms: f64) -> f32 {
    let off = mark.dt_ms.unwrap_or(0.0) / window_ms.max(1.0);
    mid + off.clamp(-1.0, 1.0) as f32 * (height / 2.0 - 3.0)
}

/// Draws one mark: a dot for a hit note, a cross for a missed one, a diamond outline for an extra hit.
fn draw_mark(painter: &egui::Painter, at: egui::Pos2, mark: Mark, r: f32) {
    let colour = mark.grade.map_or(theme::RED, grade_color);
    match mark.grade {
        Some(Grade::Missed) => {
            let s = Stroke::new(1.5_f32, colour);
            painter.line_segment([at + vec2(-r, -r), at + vec2(r, r)], s);
            painter.line_segment([at + vec2(-r, r), at + vec2(r, -r)], s);
        }
        Some(_) => {
            painter.circle_filled(at, r, colour);
        }
        None => {
            let points = vec![at + vec2(0.0, -r - 1.0), at + vec2(r + 1.0, 0.0), at + vec2(0.0, r + 1.0), at + vec2(-r - 1.0, 0.0)];
            painter.add(egui::Shape::closed_line(points, Stroke::new(1.5_f32, colour)));
        }
    }
}

/// A small picture of a whole take for a row of the history.
pub(super) fn strip(ui: &mut egui::Ui, marks: &[Mark], window_ms: f64) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(220.0, 26.0), Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, ui.visuals().faint_bg_color);
    let line = ui.visuals().widgets.noninteractive.bg_stroke;
    painter.line_segment([pos2(rect.left(), rect.center().y), pos2(rect.right(), rect.center().y)], line);
    let (start, length) = span(marks);
    for &m in marks {
        let x = rect.left() + 3.0 + ((m.t - start) / length) as f32 * (rect.width() - 6.0);
        draw_mark(&painter, pos2(x, y_of(m, rect.center().y, rect.height(), window_ms)), m, 2.0);
    }
    response
}

/// The take along its time, one row for each instrument: `bars` are the starts of its measures
/// (seconds, number as printed).
pub(super) fn timeline(ui: &mut egui::Ui, marks: &[Mark], bars: &[(f64, String)], window_ms: f64) {
    let mut lanes: Vec<Lane> = marks.iter().map(|m| m.lane).collect();
    lanes.sort();
    lanes.dedup();
    let (label_w, row_h, head) = (96.0_f32, 36.0_f32, 16.0_f32);
    // Wide enough to tell the notes apart: a long take scrolls sideways.
    let (start, length) = span(marks);
    let width = ui.available_width().max(label_w + length as f32 * 60.0).min(20_000.0);
    egui::ScrollArea::horizontal().id_salt("timeline").show(ui, |ui| {
        let (rect, response) = ui.allocate_exact_size(vec2(width, head + lanes.len() as f32 * row_h), Sense::hover());
        let painter = ui.painter_at(rect);
        let weak = ui.visuals().weak_text_color();
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        let x_of = |t: f64| rect.left() + label_w + ((t - start) / length) as f32 * (width - label_w - 8.0);
        for (t, number) in bars {
            let x = x_of(*t);
            painter.line_segment([pos2(x, rect.top() + head), pos2(x, rect.bottom())], line);
            painter.text(pos2(x + 2.0, rect.top()), Align2::LEFT_TOP, number, FontId::proportional(11.0), weak);
        }
        let mid_of = |i: usize| rect.top() + head + (i as f32 + 0.5) * row_h;
        for (i, lane) in lanes.iter().enumerate() {
            let mid = mid_of(i);
            painter.line_segment([pos2(rect.left() + label_w, mid), pos2(rect.right(), mid)], line);
            painter.text(pos2(rect.left(), mid), Align2::LEFT_CENTER, lane.label(), FontId::proportional(12.0), weak);
        }
        let mut hovered = None;
        for &m in marks {
            let Some(i) = lanes.iter().position(|l| *l == m.lane) else { continue };
            let at = pos2(x_of(m.t), y_of(m, mid_of(i), row_h, window_ms));
            draw_mark(&painter, at, m, 4.0);
            if response.hover_pos().is_some_and(|p| Rect::from_center_size(at, vec2(10.0, 10.0)).contains(p)) {
                hovered = Some(m);
            }
        }
        if let Some(m) = hovered {
            let what = m.grade.map_or("Extra hit", Grade::label);
            let timing = m.dt_ms.map_or(String::new(), |d| format!(" · {d:+.0} ms"));
            response.on_hover_text_at_pointer(format!("{} · {what}{timing}", m.lane.label()));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::html_export;

    fn mark(dt_ms: Option<f64>) -> Mark {
        Mark { t: 1.0, lane: Lane::Snare, grade: Some(Grade::Good), dt_ms }
    }

    #[test]
    fn the_exported_page_uses_the_colours_of_the_program() {
        for g in [Grade::Perfect, Grade::Good, Grade::Ok, Grade::WrongPad, Grade::Missed] {
            let c = grade_color(g);
            assert_eq!(html_export::colour(Some(g)), format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()));
        }
    }

    #[test]
    fn early_is_above_the_line_late_below_and_nothing_leaves_its_row() {
        assert_eq!(y_of(mark(None), 100.0, 36.0, 100.0), 100.0);
        assert!(y_of(mark(Some(-20.0)), 100.0, 36.0, 100.0) < 100.0);
        assert!(y_of(mark(Some(20.0)), 100.0, 36.0, 100.0) > 100.0);
        assert_eq!(y_of(mark(Some(900.0)), 100.0, 36.0, 100.0), 115.0);
    }
}
