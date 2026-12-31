//! The score as a take was played, as an SVG picture: the same drawing as on the screen, made in a
//! context of its own and written out shape by shape.

use std::fmt::Write as _;

use egui::epaint::{ColorMode, PathStroke};
use egui::{Color32, Pos2, Shape};

use crate::html_export::escape;
use crate::render::{self, LayoutOpts, ScoreCache, ScoreView};
use crate::score::Score;

use super::take::Take;

/// The width the score is laid out for, in points: the width of the exported page.
const WIDTH: f32 = 1060.0;

pub(super) fn score_svg(score: &Score, take: &Take, break_at_pause: bool) -> String {
    let ctx = egui::Context::default();
    ctx.set_visuals(egui::Visuals::light());
    let shown = take.shown(score);
    let view = ScoreView {
        score,
        score_gen: 0,
        grades: &shown.grades,
        played: &shown.played,
        playhead_q: None,
        range: take.measures(),
        zoom: 1.0,
        follow: false,
        layout: LayoutOpts { bars_per_row: 0, align_bar: 0, break_at_pause, only: Some(take.measures()) },
    };
    // Tall enough for the longest score: what is outside the screen is not drawn.
    let screen = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(WIDTH, 100_000.0));
    let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
    let mut area = screen;
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            if let Some(response) = render::show(ui, &view, &mut ScoreCache::default()).response {
                area = response.rect;
            }
        });
    });
    // As wide as what is drawn: a short range fills only the start of the row.
    let right = output.shapes.iter().map(|c| c.shape.visual_bounding_rect().right()).fold(area.left(), f32::max);
    let (w, h) = ((right - area.left() + 8.0).min(area.width()), area.height());
    // The page scales it to its width, but not a single bar to the size of a poster.
    let mut s = format!(
        r#"<svg width="{w:.0}" height="{h:.0}" viewBox="{:.0} {:.0} {w:.0} {h:.0}" style="max-width:{:.0}px" font-family="system-ui,sans-serif">"#,
        area.left(),
        area.top(),
        w * 1.6
    );
    for clipped in &output.shapes {
        shape(&mut s, &clipped.shape);
    }
    s.push_str("</svg>");
    s
}

fn css(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 0 {
        "none".to_string()
    } else if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("rgba({r},{g},{b},{:.3})", f32::from(a) / 255.0)
    }
}

fn line_css(stroke: &PathStroke) -> String {
    match &stroke.color {
        ColorMode::Solid(c) if stroke.width > 0.0 => css(*c),
        _ => "none".to_string(),
    }
}

fn points(list: &[Pos2]) -> String {
    let mut s = String::new();
    for p in list {
        let _ = write!(s, "{:.1},{:.1} ", p.x, p.y);
    }
    s
}

/// Writes the kinds of shape the score is drawn with; others are left out.
fn shape(s: &mut String, one: &Shape) {
    let _ = match one {
        Shape::Vec(list) => {
            list.iter().for_each(|inner| shape(s, inner));
            Ok(())
        }
        Shape::LineSegment { points: [a, b], stroke } => write!(
            s,
            r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="{}"/>"#,
            a.x,
            a.y,
            b.x,
            b.y,
            line_css(stroke),
            stroke.width
        ),
        Shape::Path(path) => write!(
            s,
            r#"<{} points="{}" fill="{}" stroke="{}" stroke-width="{}"/>"#,
            if path.closed { "polygon" } else { "polyline" },
            points(&path.points),
            css(path.fill),
            line_css(&path.stroke),
            path.stroke.width
        ),
        Shape::Circle(c) => write!(
            s,
            r#"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="{}" stroke="{}" stroke-width="{}"/>"#,
            c.center.x,
            c.center.y,
            c.radius,
            css(c.fill),
            if c.stroke.width > 0.0 { css(c.stroke.color) } else { "none".to_string() },
            c.stroke.width
        ),
        Shape::Rect(r) => write!(
            s,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{}" fill="{}" stroke="{}" stroke-width="{}"/>"#,
            r.rect.left(),
            r.rect.top(),
            r.rect.width(),
            r.rect.height(),
            r.rounding.nw,
            css(r.fill),
            if r.stroke.width > 0.0 { css(r.stroke.color) } else { "none".to_string() },
            r.stroke.width
        ),
        Shape::Text(text) => {
            let Some(section) = text.galley.job.sections.first() else { return };
            let colour = text.override_text_color.unwrap_or(if section.format.color == Color32::PLACEHOLDER {
                text.fallback_color
            } else {
                section.format.color
            });
            let size = text.galley.size();
            write!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="{}" textLength="{:.1}" lengthAdjust="spacingAndGlyphs" fill="{}">{}</text>"#,
                text.pos.x,
                text.pos.y + size.y * 0.78,
                section.format.font_id.size,
                size.x,
                css(colour),
                escape(&text.galley.job.text)
            )
        }
        _ => Ok(()),
    };
}
