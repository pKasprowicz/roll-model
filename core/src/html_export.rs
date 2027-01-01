//! Takes written out as one HTML page with pictures, which opens in any browser and needs no network:
//! the chosen takes listed in a side panel, then for each its rating, its score as played (a picture
//! the program draws), every note along the time of the take, the spread of the timing and the figures.

use std::fmt::Write as _;

use crate::analysis::{Grade, Report};
use crate::drums::Lane;

/// One note of the score (hit or missed) or one extra hit, at its time in the take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    /// Seconds from the first beat.
    pub t: f64,
    pub lane: Lane,
    /// `None`: an extra hit, which belongs to no note.
    pub grade: Option<Grade>,
    /// Late is positive; `None` for a missed note and an extra hit.
    pub dt_ms: Option<f64>,
}

/// One take as the page shows it. `text` and `csv` are the take in words and as a table
/// (`export::take_report_text`, `export::take_csv`), carried inside the page.
pub struct TakePage<'a> {
    /// Tells the takes of the page apart.
    pub number: usize,
    /// The score or rudiment.
    pub title: String,
    /// Its measures or repetitions.
    pub what: String,
    pub bpm: f64,
    /// Takes with the same number were recorded one after the other, as passes of one recording.
    pub run: usize,
    /// Which pass of that recording it is, from 0; `None` when the recording had one pass.
    pub pass: Option<usize>,
    pub report: &'a Report,
    pub marks: Vec<Mark>,
    /// The starts of the measures: seconds, and the number as printed.
    pub bars: Vec<(f64, String)>,
    pub window_ms: f64,
    /// The score as it was played, as an `<svg>` element made by the program.
    pub score_svg: String,
    pub text: String,
    pub csv: String,
}

/// What a take is called: its recording, and the pass within it.
pub fn take_name(run: usize, pass: Option<usize>) -> String {
    match pass {
        Some(pass) => format!("Recording {run} · take {pass}"),
        None => format!("Recording {run}"),
    }
}

/// Text made safe to put into the page or an attribute.
pub fn escape(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\'' => s.push_str("&#39;"),
            c => s.push(c),
        }
    }
    s
}

/// The colour of a grade, as in the program; `None` is an extra hit.
pub fn colour(grade: Option<Grade>) -> &'static str {
    match grade {
        Some(Grade::Perfect) => "#2eb85c",
        Some(Grade::Good) => "#8bc34a",
        Some(Grade::Ok) => "#f2b134",
        Some(Grade::WrongPad) => "#f27a1d",
        Some(Grade::Missed) | None => "#e03e3e",
    }
}

fn rating_colour(overall: f64) -> &'static str {
    match overall {
        o if o >= 90.0 => colour(Some(Grade::Perfect)),
        o if o >= 75.0 => colour(Some(Grade::Good)),
        o if o >= 60.0 => colour(Some(Grade::Ok)),
        _ => colour(Some(Grade::Missed)),
    }
}

/// A `data:` address holding `text`, so that a link can offer it as a file.
fn data_url(mime: &str, text: &str) -> String {
    let mut s = format!("data:{mime};charset=utf-8,");
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            s.push(b as char);
        } else {
            let _ = write!(s, "%{b:02X}");
        }
    }
    s
}

/// The span of time a picture of the marks covers: its start and length.
pub fn span(marks: &[Mark]) -> (f64, f64) {
    let first = marks.first().map_or(0.0, |m| m.t).min(0.0);
    let last = marks.last().map_or(1.0, |m| m.t);
    (first, (last - first).max(0.5))
}

/// How far from the middle of a row of height `height` a mark sits: early above, late below.
fn offset(mark: Mark, height: f64, window_ms: f64) -> f64 {
    (mark.dt_ms.unwrap_or(0.0) / window_ms.max(1.0)).clamp(-1.0, 1.0) * (height / 2.0 - 3.0)
}

fn mark_svg(s: &mut String, m: Mark, x: f64, y: f64, r: f64) {
    let c = colour(m.grade);
    let tip = format!(
        "<title>{} · {}{}</title>",
        escape(m.lane.label()),
        m.grade.map_or("Extra hit", Grade::label),
        m.dt_ms.map_or(String::new(), |d| format!(" · {d:+.0} ms"))
    );
    let _ = match m.grade {
        Some(Grade::Missed) => write!(
            s,
            r#"<path d="M{:.1} {:.1}l{d:.1} {d:.1}m0 -{d:.1}l-{d:.1} {d:.1}" stroke="{c}" stroke-width="1.5">{tip}</path>"#,
            x - r,
            y - r,
            d = 2.0 * r
        ),
        Some(_) => write!(s, r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r}" fill="{c}">{tip}</circle>"#),
        None => write!(
            s,
            r#"<path d="M{x:.1} {:.1}L{:.1} {y:.1}L{x:.1} {:.1}L{:.1} {y:.1}Z" fill="none" stroke="{c}" stroke-width="1.5">{tip}</path>"#,
            y - r - 1.0,
            x + r + 1.0,
            y + r + 1.0,
            x - r - 1.0
        ),
    };
}

/// The small picture of a whole take.
fn strip_svg(marks: &[Mark], window_ms: f64) -> String {
    let (w, h) = (220.0, 26.0);
    let mut s = format!(
        r##"<svg class="strip" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" rx="3" fill="#f2f2f2"/><path d="M0 13H{w}" stroke="#ccc"/>"##
    );
    let (start, length) = span(marks);
    for &m in marks {
        let x = 3.0 + (m.t - start) / length * (w - 6.0);
        mark_svg(&mut s, m, x, h / 2.0 + offset(m, h, window_ms), 2.0);
    }
    s.push_str("</svg>");
    s
}

/// Every note along the time of the take, one row for each instrument.
fn timeline_svg(take: &TakePage) -> String {
    let mut lanes: Vec<Lane> = take.marks.iter().map(|m| m.lane).collect();
    lanes.sort();
    lanes.dedup();
    let (label, row, head) = (96.0, 36.0, 16.0);
    let (start, length) = span(&take.marks);
    let width = (label + length * 60.0).clamp(900.0, 20_000.0);
    let height = head + lanes.len() as f64 * row;
    let x_of = |t: f64| label + (t - start) / length * (width - label - 8.0);
    let mut s = format!(r#"<svg width="{width:.0}" height="{height:.0}" viewBox="0 0 {width:.0} {height:.0}">"#);
    for (t, number) in &take.bars {
        let x = x_of(*t);
        let _ = write!(
            s,
            r##"<path d="M{x:.1} {head}V{height:.0}" stroke="#ddd"/><text x="{:.1}" y="11" class="axis">{}</text>"##,
            x + 2.0,
            escape(number)
        );
    }
    let mid_of = |i: usize| head + (i as f64 + 0.5) * row;
    for (i, lane) in lanes.iter().enumerate() {
        let mid = mid_of(i);
        let _ = write!(
            s,
            r##"<path d="M{label} {mid:.1}H{width:.0}" stroke="#ddd"/><text x="0" y="{:.1}" class="axis">{}</text>"##,
            mid + 4.0,
            escape(lane.label())
        );
    }
    for &m in &take.marks {
        if let Some(i) = lanes.iter().position(|l| *l == m.lane) {
            mark_svg(&mut s, m, x_of(m.t), mid_of(i) + offset(m, row, take.window_ms), 4.0);
        }
    }
    s.push_str("</svg>");
    s
}

/// How many matched hits fell how far from their note.
fn histogram_svg(report: &Report, window_ms: f64) -> String {
    const BINS: usize = 21;
    let half = window_ms.max(20.0);
    let bin = 2.0 * half / BINS as f64;
    let mut counts = [0usize; BINS];
    for d in report.results.iter().filter_map(|r| r.dt) {
        let i = ((d.0 + half) / bin).floor();
        if i >= 0.0 && (i as usize) < BINS {
            counts[i as usize] += 1;
        }
    }
    let max = counts.iter().copied().max().unwrap_or(0).max(1);
    let (w, h, plot) = (630.0, 130.0, 108.0);
    let column = w / BINS as f64;
    let mut s = format!(r#"<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#);
    for (i, n) in counts.iter().enumerate() {
        let centre = (-half + (i as f64 + 0.5) * bin).abs();
        let grade = if centre <= 20.0 {
            Grade::Perfect
        } else if centre <= 45.0 {
            Grade::Good
        } else {
            Grade::Ok
        };
        let tall = plot * *n as f64 / max as f64;
        let _ = write!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{tall:.1}" rx="2" fill="{}"><title>{n}</title></rect>"#,
            i as f64 * column + 1.0,
            plot - tall,
            column - 2.0,
            colour(Some(grade))
        );
    }
    let _ = write!(
        s,
        r##"<path d="M{mid} 0V{plot}" stroke="#888"/><text x="0" y="125" class="axis">early −{half:.0} ms</text><text x="{mid}" y="125" class="axis" text-anchor="middle">0</text><text x="{w}" y="125" class="axis" text-anchor="end">late +{half:.0} ms</text></svg>"##,
        mid = w / 2.0
    );
    s
}

/// The ratings of the takes side by side, when there is more than one.
fn ratings_svg(takes: &[TakePage]) -> String {
    let column = 56.0;
    let width = takes.len() as f64 * column;
    let mut s = format!(r#"<svg width="{width}" height="150" viewBox="0 0 {width} 150">"#);
    for (i, t) in takes.iter().enumerate() {
        let x = i as f64 * column;
        let tall = t.report.overall.clamp(0.0, 100.0);
        let _ = write!(
            s,
            r##"<a href="#take{n}"><rect x="{:.0}" y="{:.1}" width="36" height="{tall:.1}" rx="3" fill="{}"/><text x="{mid}" y="{:.1}" class="axis" text-anchor="middle">{:.0}</text><text x="{mid}" y="132" class="axis" text-anchor="middle">rec {}</text><text x="{mid}" y="145" class="axis" text-anchor="middle">{}</text></a>"##,
            x + 10.0,
            118.0 - tall,
            rating_colour(t.report.overall),
            114.0 - tall,
            t.report.overall,
            t.run,
            t.pass.map_or(String::new(), |p| format!("take {p}")),
            n = t.number,
            mid = x + 28.0,
        );
    }
    s.push_str("</svg>");
    s
}

fn section(s: &mut String, t: &TakePage) {
    let r = t.report;
    let title = escape(&t.title);
    let _ = write!(
        s,
        r#"<section id="take{n}"><h2>{name} · {title}</h2><p class="what">{what} · {bpm:.0} BPM</p><div class="head"><div class="letter" style="color:{c}">{letter}</div><div class="total">{overall:.1}<small> / 100</small></div>"#,
        n = t.number,
        name = take_name(t.run, t.pass),
        what = escape(&t.what),
        bpm = t.bpm,
        c = rating_colour(r.overall),
        letter = escape(r.letter()),
        overall = r.overall,
    );
    s.push_str(r#"</div><div class="tabs"><button type="button" data-view="recording">Recording</button><button type="button" data-view="performance">Performance</button></div>"#);
    // The recording: what it looked like and what to make of it.
    let _ = write!(s, r#"<div class="recording"><h3>On the score</h3><div class="score">{}</div>"#, t.score_svg);
    let _ = write!(
        s,
        r#"<h3>How it went</h3><p class="what">A dot is a note that was hit (above the line: early, below: late), a cross a missed note, a diamond an extra hit.</p><div class="wide">{}</div>"#,
        timeline_svg(t)
    );
    if !r.feedback.is_empty() {
        s.push_str("<h3>Feedback</h3><ul>");
        for f in &r.feedback {
            let _ = write!(s, "<li>{}</li>", escape(f));
        }
        s.push_str("</ul>");
    }
    // The performance: the figures and the timing.
    s.push_str(r#"</div><div class="performance"><div class="head">"#);
    let tiles = [
        ("Note accuracy", format!("{:.0}%", r.accuracy * 100.0)),
        ("Average offset", format!("{:+.0} ms", r.mean_dt_ms)),
        ("Consistency", format!("±{:.0} ms", r.std_dt_ms)),
        ("Tempo drift", format!("{:+.0} ms/min", r.drift_ms_per_min)),
        ("Perfect / Good / OK", format!("{} / {} / {}", r.perfect, r.good, r.ok)),
        ("Wrong / Missed / Extra", format!("{} / {} / {}", r.wrong_pad, r.missed, r.extra)),
        ("Dynamics", r.dynamics_score.map_or("n/a".to_string(), |d| format!("{:.0}%", d * 100.0))),
    ];
    for (name, value) in tiles {
        let _ = write!(s, r#"<div class="tile"><span>{name}</span><b>{value}</b></div>"#);
    }
    s.push_str("</div>");
    let _ = write!(s, r#"<h3>Timing distribution</h3><div class="wide">{}</div>"#, histogram_svg(r, t.window_ms));
    if !r.hands.is_empty() {
        s.push_str("<h3>Per hand</h3><p class=\"what\">By the written sticking; extra hits belong to neither hand.</p><div class=\"wide\"><table><tr><th>Hand</th><th>Rating</th><th>Accuracy</th><th>Strokes hit</th><th>Offset</th></tr>");
        for (hand, hs) in &r.hands {
            let offset = if hs.hit > 0 { format!("{:+.0} ms", hs.mean_dt_ms) } else { "–".to_string() };
            let _ = write!(
                s,
                "<tr><td>{}</td><td>{:.0} ({})</td><td>{:.0}%</td><td>{} of {}</td><td>{offset}</td></tr>",
                hand.label(),
                hs.score,
                hs.letter(),
                hs.accuracy * 100.0,
                hs.hit,
                hs.expected
            );
        }
        s.push_str("</table></div>");
    }
    s.push_str("<h3>Per instrument</h3><div class=\"wide\"><table><tr><th>Instrument</th><th>Expected</th><th>Hit</th><th>Missed</th><th>Wrong pad</th><th>Extra</th><th>Offset</th><th>Velocity</th></tr>");
    for (lane, ls) in &r.lanes {
        let (offset, velocity) = if ls.hit > 0 {
            (format!("{:+.0} ± {:.0} ms", ls.mean_dt_ms, ls.std_dt_ms), format!("{:.0}", ls.mean_velocity))
        } else {
            ("–".to_string(), "–".to_string())
        };
        let _ = write!(
            s,
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{offset}</td><td>{velocity}</td></tr>",
            escape(lane.label()),
            ls.expected,
            ls.hit,
            ls.missed,
            ls.wrong_pad,
            ls.extra
        );
    }
    s.push_str("</table></div>");
    let _ = write!(
        s,
        r#"<details><summary>Settings and every note</summary><p><a download="take_{}.csv" href="{}">Save as CSV (for a spreadsheet)</a></p><pre>{}</pre></details></div></section>"#,
        t.number,
        data_url("text/csv", &t.csv),
        escape(&t.text)
    );
}

const STYLE: &str = "body{font:15px/1.45 system-ui,sans-serif;margin:0;display:flex;align-items:flex-start;color:#222;background:#fff}\
nav{position:sticky;top:0;box-sizing:border-box;flex:0 0 280px;height:100vh;overflow-y:auto;padding:14px;background:#f4f6f9;border-right:1px solid #e0e4ea}\
main{flex:1;min-width:0;max-width:1100px;padding:20px}\
h1{margin-bottom:0}h2{border-top:3px solid #3d8bfd;padding-top:14px;margin-top:34px;margin-bottom:0}h3{margin:22px 0 6px}\
nav summary{margin-top:0;font-weight:700;font-size:14px}nav>details{margin-top:16px}nav .run summary{margin:4px 4px 0;font-weight:400;font-size:12px;color:#777}nav .run{border:1px solid #c5d6f3;border-radius:8px;padding:0 4px 4px;margin:6px 0}\
nav a{display:block;margin-top:4px;padding:5px 8px;border-radius:6px;background:#fff;color:inherit;text-decoration:none}nav a:hover,nav a:focus{background:#e3edff}\
nav a span{display:block;font-size:12px;color:#777}nav a em{float:right;font-style:normal;font-weight:700}nav svg{display:block;max-width:100%}\
.what{color:#777;margin:2px 0 8px}.head{display:flex;flex-wrap:wrap;gap:10px;align-items:center}\
.letter{font-size:52px;font-weight:700}.total{font-size:28px;font-weight:700;margin-right:12px}.total small{font-size:14px;color:#777}\
.tile{background:#f4f6f9;border-radius:8px;padding:6px 12px}.tile span{display:block;font-size:12px;color:#777}\
.wide{overflow-x:auto}.wide svg{display:block}.score svg{width:100%;height:auto}svg .axis{font:11px system-ui,sans-serif;fill:#666}\
table{border-collapse:collapse}td,th{padding:4px 10px;border-bottom:1px solid #e5e5e5;text-align:left;white-space:nowrap}\
pre{background:#f4f6f9;padding:10px;overflow:auto;font-size:12px}summary{cursor:pointer;margin-top:16px}\
@media(max-width:760px),print{body{display:block}nav{position:static;height:auto;border-right:0}}\
.tabs{display:none;gap:4px;border-bottom:2px solid #e0e4ea;margin:14px 0 4px}body.js .tabs{display:flex}\
.tabs button{font:inherit;color:inherit;border:0;border-bottom:3px solid transparent;margin-bottom:-2px;background:none;padding:8px 18px;cursor:pointer}\
body:not(.perf) button[data-view=recording],body.perf button[data-view=performance]{border-bottom-color:#3d8bfd;font-weight:700}\
body.js section:not(.on),body.js:not(.perf) .performance,body.js.perf .recording{display:none}body.js nav a.on{background:#e3edff;outline:2px solid #3d8bfd}\
@media print{section details,.all,.tabs{display:none!important}section{break-before:page}body.js section,body.js .recording,body.js .performance{display:block!important}}";

/// Shows one take at a time, and one of its two views. Without it the page shows everything.
const SCRIPT: &str = "document.body.classList.add('js');\
function show(id){var s=document.getElementById(id)||document.querySelector('section');if(!s)return;\
document.querySelectorAll('section').forEach(function(x){x.classList.toggle('on',x===s)});\
document.querySelectorAll('nav a').forEach(function(a){a.classList.toggle('on',a.getAttribute('href')==='#'+s.id)})}\
document.addEventListener('click',function(e){var a=e.target.closest('a[href^=\"#take\"]'),b=e.target.closest('button[data-view]');\
if(a){e.preventDefault();show(a.getAttribute('href').slice(1));document.querySelector('main').scrollIntoView()}\
if(b)document.body.classList.toggle('perf',b.dataset.view==='performance')});\
show(location.hash.slice(1));";

/// The takes by score or rudiment, and under each the recordings with their passes, everything in
/// the order it first appears.
fn groups<'a, 'b>(takes: &'a [TakePage<'b>]) -> Vec<(&'a str, Vec<Vec<&'a TakePage<'b>>>)> {
    let mut groups: Vec<(&str, Vec<Vec<&TakePage>>)> = Vec::new();
    for t in takes {
        let i = groups.iter().position(|(title, _)| *title == t.title).unwrap_or_else(|| {
            groups.push((&t.title, Vec::new()));
            groups.len() - 1
        });
        match groups[i].1.iter_mut().find(|passes| passes[0].run == t.run) {
            Some(passes) => passes.push(t),
            None => groups[i].1.push(vec![t]),
        }
    }
    groups
}

/// One take in the side panel.
fn entry(s: &mut String, t: &TakePage) {
    let r = t.report;
    let _ = write!(
        s,
        r##"<a href="#take{n}"><em style="color:{c}">{overall:.0} {letter}</em><b>{name}</b><span>{what} · {bpm:.0} BPM</span><span>{accuracy:.0}% · {mean:+.0} ± {std:.0} ms · {extra} extra</span>{strip}</a>"##,
        n = t.number,
        name = t.pass.map_or_else(|| take_name(t.run, None), |p| format!("Take {p}")),
        c = rating_colour(r.overall),
        overall = r.overall,
        letter = escape(r.letter()),
        what = escape(&t.what),
        bpm = t.bpm,
        accuracy = r.accuracy * 100.0,
        mean = r.mean_dt_ms,
        std = r.std_dt_ms,
        extra = r.extra,
        strip = strip_svg(&t.marks, t.window_ms),
    );
}

/// The page for `takes`: the list at the side and the takes themselves in the same order, by score
/// or rudiment with the passes of one recording together.
pub fn takes_html(version: &str, written: &str, takes: &[TakePage]) -> String {
    let mut s = format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>Roll Model: takes</title><style>{STYLE}</style></head><body><nav aria-label=\"Takes\">"
    );
    let groups = groups(takes);
    for (title, runs) in &groups {
        let _ = write!(s, "<details open><summary>{}</summary>", escape(title));
        for passes in runs {
            let framed = passes.iter().any(|p| p.pass.is_some());
            if framed {
                let mean = passes.iter().map(|p| p.report.overall).sum::<f64>() / passes.len() as f64;
                let _ = write!(
                    s,
                    r#"<details class="run" open><summary>Recording {} · {} passes · mean {mean:.0}</summary>"#,
                    passes[0].run,
                    passes.len()
                );
            }
            for t in passes {
                entry(&mut s, t);
            }
            if framed {
                s.push_str("</details>");
            }
        }
        s.push_str("</details>");
    }
    let _ = write!(
        s,
        "</nav><main><h1>Roll Model: takes</h1><p class=\"what\">Version {} · written {} UTC</p>",
        escape(version),
        escape(written)
    );
    if takes.len() > 1 {
        let _ = write!(
            s,
            r#"<details class="all"><summary>All takes side by side</summary><div class="wide">{}</div></details>"#,
            ratings_svg(takes)
        );
    }
    for t in groups.iter().flat_map(|(_, runs)| runs).flatten() {
        section(&mut s, t);
    }
    let _ = writeln!(s, "</main><script>{SCRIPT}</script></body></html>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{analyze, expected_notes, Tolerances};
    use crate::score::Score;
    use crate::units::Seconds;

    #[test]
    fn the_page_shows_every_take_groups_the_passes_and_escapes_what_came_from_a_file() {
        let score = Score::click_bar(4, 1);
        let expected = expected_notes(&score, 0, 0, 1.0);
        let report = analyze(&expected, &[], &Tolerances::default(), Seconds::INFINITY);
        let take = |number, run| TakePage {
            number,
            title: "<script>\"A&B\"".into(),
            what: "measures 1–1".into(),
            bpm: 100.0,
            run,
            pass: (run == 1).then(|| number - 1),
            report: &report,
            marks: vec![Mark { t: 0.0, lane: Lane::Snare, grade: Some(Grade::Missed), dt_ms: None }],
            bars: vec![(0.0, "1".into())],
            window_ms: 100.0,
            score_svg: "<svg id=\"score\"></svg>".into(),
            text: "a <text>".into(),
            csv: "a,b\n".into(),
        };
        let page = takes_html("9.9.9", "now", &[take(1, 1), take(2, 1), take(3, 2)]);
        for n in 1..=3 {
            assert!(page.contains(&format!("<section id=\"take{n}\">")));
        }
        assert_eq!(page.matches("Recording 1 · 2 passes").count(), 1);
        assert!(page.contains("<details class=\"run\" open><summary>Recording 1"), "the groups fold");
        assert!(page.contains("<details class=\"all\"><summary>"), "the bars are folded away at first");
        assert!(page.contains("<h2>Recording 1 · take 0 ·") && page.contains("<h2>Recording 2 ·"), "passes count from 0");
        assert_eq!(page.matches("data-view=\"performance\">Performance").count(), 3, "two tabs on each take");
        let side = &page[page.find("<nav").unwrap()..page.find("</nav>").unwrap()];
        for n in 1..=3 {
            assert!(side.contains(&format!("href=\"#take{n}\"")), "take {n} is listed at the side");
        }
        assert!(!page.contains("<script>\"") && page.contains("&lt;script&gt;&quot;A&amp;B&quot;"));
        assert!(page.contains("a &lt;text&gt;") && page.contains("data:text/csv;charset=utf-8,a%2Cb%0A"));
        assert!(!page.contains("http"), "the page needs no network");
    }
}
