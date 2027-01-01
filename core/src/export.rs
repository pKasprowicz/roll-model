//! A take written out: as a table for a spreadsheet, and as a text report of its statistics.

use crate::analysis::{Expected, Hit, Report};
use crate::score::Score;
use crate::stats;

pub const CSV_HEADER: &str = "measure,beat,instrument,expected_ms,played_ms,offset_ms,midi_note,velocity,grade";

/// One CSV field: quoted, with quotes doubled, when it holds a comma, a quote or a line break.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

/// The CSV of a take: a row for each expected note (with the hit that matched it, if any), then a
/// row for each hit that matched no note. `expected` and `report.results` go together.
pub fn take_csv(score: &Score, expected: &[Expected], hits: &[Hit], report: &Report) -> String {
    let mut s = format!("{CSV_HEADER}\n");
    for (e, r) in expected.iter().zip(&report.results) {
        let n = &score.notes[e.note_idx];
        let m = &score.measures[n.measure];
        let beat = (n.q - m.start_q) / m.beat_q() + 1.0;
        let (played, note, vel) = r
            .hit
            .map(|h| {
                let h = &hits[h];
                (format!("{:.1}", h.t.millis()), h.note.to_string(), h.velocity.to_string())
            })
            .unwrap_or_default();
        s.push_str(&format!(
            "{},{:.3},{},{:.1},{},{},{},{},{}\n",
            field(&m.number),
            beat,
            field(e.lane.label()),
            e.t.millis(),
            played,
            r.dt.map(|d| format!("{d:.1}")).unwrap_or_default(),
            note,
            vel,
            field(r.outcome.label())
        ));
    }
    for (hi, h) in hits.iter().enumerate() {
        if report.hit_match[hi].is_none() {
            s.push_str(&format!(",,{},,{:.1},,{},{},Extra\n", field(h.lane.label()), h.t.millis(), h.note, h.velocity));
        }
    }
    s
}

/// What a text report says besides the statistics: facts about the program, the settings and the
/// take, as (name, value) lines in sections, so that two reports can be set side by side.
pub struct ReportFacts {
    pub sections: Vec<(String, Vec<(String, String)>)>,
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

fn signed(v: f64) -> String {
    format!("{v:+.1}")
}

/// The statistics of a take as plain text: the facts, the figures of the report, the offsets by
/// instrument, by measure and by third of the take (to see a drift or a shift), the percentiles of
/// the offsets, and every note with its offset. For comparing takes made with two builds or two
/// settings; `expected` and `report.results` go together.
pub fn take_report_text(facts: &ReportFacts, score: &Score, expected: &[Expected], hits: &[Hit], report: &Report) -> String {
    let mut s = String::from("Roll Model: take report\n");
    for (title, lines) in &facts.sections {
        s.push_str(&format!("\n== {title}\n"));
        for (name, value) in lines {
            s.push_str(&format!("{name}: {value}\n"));
        }
    }

    let r = report;
    s.push_str("\n== Result\n");
    s.push_str(&format!("Overall: {:.1} / 100 ({})\n", r.overall, r.letter()));
    s.push_str(&format!("Note accuracy: {:.1}%\n", r.accuracy * 100.0));
    s.push_str(&format!("Notes graded: {}\n", r.evaluated));
    s.push_str(&format!("Perfect / Good / OK: {} / {} / {}\n", r.perfect, r.good, r.ok));
    s.push_str(&format!("Wrong pad / Missed / Extra: {} / {} / {}\n", r.wrong_pad, r.missed, r.extra));
    s.push_str(&format!("Average offset: {} ms (positive = late)\n", signed(r.mean_dt_ms)));
    s.push_str(&format!("Average |offset|: {:.1} ms\n", r.mean_abs_dt_ms));
    s.push_str(&format!("Consistency (std. dev.): {:.1} ms\n", r.std_dt_ms));
    s.push_str(&format!("Tempo drift: {:+.0} ms/min\n", r.drift_ms_per_min));
    s.push_str(&format!("Timing score: {:.0}%\n", r.timing_score * 100.0));
    s.push_str(&format!("Dynamics (accents/ghosts): {}\n", r.dynamics_score.map_or("n/a".to_string(), |d| format!("{:.0}%", d * 100.0))));

    let dts: Vec<f64> = r.results.iter().filter_map(|x| x.dt.map(|d| d.0)).collect();
    s.push_str("\n== Offsets of the hits that were matched (ms, positive = late)\n");
    if dts.is_empty() {
        s.push_str("none\n");
    } else {
        let mut sorted = dts.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let pick = |p: f64| sorted[((sorted.len() - 1) as f64 * p).round() as usize];
        s.push_str(&format!("count: {}\n", dts.len()));
        s.push_str(&format!(
            "min / 10% / median / 90% / max: {:.1} / {:.1} / {:.1} / {:.1} / {:.1}\n",
            pick(0.0),
            pick(0.1),
            stats::median(&mut sorted.clone()),
            pick(0.9),
            pick(1.0)
        ));
        // By third of the take, in the order of the notes: a drift shows as the means moving, a shift as all moving together.
        let thirds: Vec<f64> = (0..3)
            .map(|k| {
                let from = dts.len() * k / 3;
                let to = dts.len() * (k + 1) / 3;
                mean(&dts[from..to])
            })
            .collect();
        s.push_str(&format!(
            "mean of the first / second / last third of the take: {} / {} / {}\n",
            signed(thirds[0]),
            signed(thirds[1]),
            signed(thirds[2])
        ));
    }

    if !r.hands.is_empty() {
        s.push_str("\n== By hand (as the sticking is written)\n");
        s.push_str("hand | rating | accuracy % | strokes hit | mean offset ms | mean velocity unaccented\n");
        for (hand, hs) in &r.hands {
            s.push_str(&format!(
                "{} | {:.0} ({}) | {:.0} | {} of {} | {} | {:.0}\n",
                hand.label(),
                hs.score,
                hs.letter(),
                hs.accuracy * 100.0,
                hs.hit,
                hs.expected,
                if hs.hit > 0 { signed(hs.mean_dt_ms) } else { "-".into() },
                hs.mean_velocity
            ));
        }
    }

    s.push_str("\n== By instrument\n");
    s.push_str("instrument | expected | hit | missed | wrong pad | extra | mean offset ms | std ms | mean velocity\n");
    for (lane, ls) in &r.lanes {
        s.push_str(&format!(
            "{} | {} | {} | {} | {} | {} | {} | {:.1} | {:.0}\n",
            lane.label(),
            ls.expected,
            ls.hit,
            ls.missed,
            ls.wrong_pad,
            ls.extra,
            if ls.hit > 0 { signed(ls.mean_dt_ms) } else { "-".into() },
            ls.std_dt_ms,
            ls.mean_velocity
        ));
    }

    s.push_str("\n== By measure (printed number)\n");
    s.push_str("measure | notes | hit | mean offset ms\n");
    let mut order: Vec<usize> = Vec::new();
    let mut per_measure: std::collections::BTreeMap<usize, (usize, Vec<f64>)> = std::collections::BTreeMap::new();
    for (e, res) in expected.iter().zip(&r.results) {
        let m = score.notes[e.note_idx].measure;
        if !per_measure.contains_key(&m) {
            order.push(m);
        }
        let entry = per_measure.entry(m).or_default();
        entry.0 += 1;
        if let Some(d) = res.dt {
            entry.1.push(d.0);
        }
    }
    for m in order {
        let (notes, dts) = &per_measure[&m];
        s.push_str(&format!(
            "{} | {} | {} | {}\n",
            score.measures[m].number,
            notes,
            dts.len(),
            if dts.is_empty() { "-".into() } else { signed(mean(dts)) }
        ));
    }

    if !r.feedback.is_empty() {
        s.push_str("\n== Feedback\n");
        for f in &r.feedback {
            s.push_str(&format!("- {f}\n"));
        }
    }

    s.push_str("\n== Every note\n");
    s.push_str("measure | beat | instrument | expected ms | played ms | offset ms | velocity | grade\n");
    for (e, res) in expected.iter().zip(&r.results) {
        let n = &score.notes[e.note_idx];
        let m = &score.measures[n.measure];
        let beat = (n.q - m.start_q) / m.beat_q() + 1.0;
        let (played, vel) = res
            .hit
            .map(|h| (format!("{:.1}", hits[h].t.millis()), hits[h].velocity.to_string()))
            .unwrap_or_else(|| ("-".into(), "-".into()));
        s.push_str(&format!(
            "{} | {:.3} | {} | {:.1} | {} | {} | {} | {}\n",
            m.number,
            beat,
            e.lane.label(),
            e.t.millis(),
            played,
            res.dt.map_or("-".to_string(), |d| format!("{d:.1}")),
            vel,
            res.outcome.label()
        ));
    }
    for (hi, h) in hits.iter().enumerate() {
        if r.hit_match[hi].is_none() {
            s.push_str(&format!("- | - | {} | - | {:.1} | - | {} | Extra\n", h.lane.label(), h.t.millis(), h.velocity));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{analyze, expected_notes, Tolerances};
    use crate::drums::Lane;
    use crate::units::Seconds;

    fn a_take() -> (Score, Vec<Expected>, Vec<Hit>, Report) {
        let score = Score::click_bar(4, 1);
        let expected = expected_notes(&score, 0, 0, 1.0);
        let hits: Vec<Hit> = expected
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 1)
            .map(|(i, e)| Hit { t: e.t + Seconds(if i == 2 { 0.02 } else { 0.0 }), note: 38, velocity: 90, lane: e.lane })
            .chain([Hit { t: Seconds(0.1), note: 49, velocity: 100, lane: Lane::Crash1 }])
            .collect();
        let report = analyze(&expected, &hits, &Tolerances::default(), Seconds::INFINITY);
        (score, expected, hits, report)
    }

    #[test]
    fn the_text_report_has_the_facts_the_figures_the_groups_and_every_note() {
        let (score, expected, hits, report) = a_take();
        let facts = ReportFacts {
            sections: vec![
                ("Program".into(), vec![("Version".into(), "9.9.9".into())]),
                ("Take".into(), vec![("Take".into(), "1".into())]),
            ],
        };
        let text = take_report_text(&facts, &score, &expected, &hits, &report);
        assert!(text.starts_with("Roll Model: take report\n"));
        for want in [
            "== Program\nVersion: 9.9.9",
            "== Take\nTake: 1",
            "== Result",
            "Notes graded: ",
            "Wrong pad / Missed / Extra: ",
            "== Offsets of the hits that were matched",
            "min / 10% / median / 90% / max: ",
            "mean of the first / second / last third of the take: ",
            "== By instrument",
            "== By measure (printed number)",
            "== Every note",
        ] {
            assert!(text.contains(want), "missing {want:?} in\n{text}");
        }
        let notes: Vec<&str> = text.split("== Every note\n").nth(1).unwrap().lines().collect();
        assert_eq!(notes.len(), 1 + expected.len() + 1, "a header, a line for each note and one for the extra hit:\n{text}");
        assert!(notes[2].ends_with("| Missed"), "{}", notes[2]);
        assert!(notes[3].contains("| 20.0 |"), "the third note is 20 ms late: {}", notes[3]);
        assert!(notes.last().unwrap().ends_with("| Extra"));
        // The 20 ms shows in the figures: the matched offsets are 0, 20, 0 (a missed note has none).
        assert!(text.contains("max: 0.0 / 0.0 / 0.0 / 20.0 / 20.0") || text.contains("/ 20.0\n"), "{text}");
    }

    #[test]
    fn the_text_report_of_a_take_with_nothing_matched_says_none() {
        let score = Score::click_bar(4, 1);
        let expected = expected_notes(&score, 0, 0, 1.0);
        let report = analyze(&expected, &[], &Tolerances::default(), Seconds::INFINITY);
        let text = take_report_text(&ReportFacts { sections: vec![] }, &score, &expected, &[], &report);
        assert!(text.contains("== Offsets of the hits that were matched (ms, positive = late)\nnone\n"), "{text}");
    }

    #[test]
    fn a_field_with_a_comma_or_a_quote_is_quoted() {
        assert_eq!(field("12"), "12");
        assert_eq!(field("12,a"), "\"12,a\"");
        assert_eq!(field("say \"x\""), "\"say \"\"x\"\"\"");
        assert_eq!(field("a\nb"), "\"a\nb\"");
    }

    #[test]
    fn a_take_becomes_one_row_for_each_note_and_one_for_each_extra_hit() {
        let mut score = Score::click_bar(4, 1);
        score.measures[0].number = "7,b".into(); // a printed number as odd as a file may hold
        let expected = expected_notes(&score, 0, 0, 1.0);
        // The second note is missed, the third is 20 ms late, and an extra crash comes.
        let mut hits: Vec<Hit> = expected
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 1)
            .map(|(i, e)| Hit { t: e.t + Seconds(if i == 2 { 0.02 } else { 0.0 }), note: 38, velocity: 90, lane: e.lane })
            .collect();
        hits.push(Hit { t: Seconds(0.1), note: 49, velocity: 100, lane: Lane::Crash1 });
        let report = analyze(&expected, &hits, &Tolerances::default(), Seconds::INFINITY);
        let csv = take_csv(&score, &expected, &hits, &report);
        let rows: Vec<&str> = csv.lines().collect();
        assert_eq!(rows[0], CSV_HEADER);
        assert_eq!(rows.len(), 1 + expected.len() + 1, "{csv}");
        assert!(rows[1].starts_with("\"7,b\",1.000,"), "the measure number is quoted: {}", rows[1]);
        assert!(rows[2].ends_with(",,,,Missed"), "{}", rows[2]);
        assert!(rows[3].contains(",20.0,"), "{}", rows[3]);
        assert!(rows.last().unwrap().ends_with(",Extra"));
        for row in &rows[1..] {
            // Without the quoted number every row has as many fields as the header.
            let unquoted = row.replacen("\"7,b\"", "x", 1);
            assert_eq!(unquoted.split(',').count(), CSV_HEADER.split(',').count(), "{row}");
        }
    }
}
