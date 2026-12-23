//! Ribbon toolbar building blocks: tabs, large and small icon buttons, and labelled groups.
//! Icons are simple line drawings painted with egui shapes, so they follow the theme colours.

use super::theme;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, Sense,
    Shape, Stroke, StrokeKind, TextStyle, Ui,
};
use std::f32::consts::{PI, TAU};

/// Ribbon button icons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ic {
    New,
    Open,
    Save,
    SaveAs,
    Undo,
    Redo,
    Copy,
    Delete,
    Merge,
    Link,
    SelectAll,
    Invert,
    Parents,
    Children,
    Neighbours,
    SameType,
    Leaves,
    Bookmark,
    ByType,
    Path,
    ClearPath,
    Fit,
    ZoomReset,
    Graph,
    List,
    Collections,
    Eye,
    Organic,
    Tree,
    Circle,
    Block,
    Central,
    Run,
    Machine,
    Manage,
    Script,
    Stop,
    Import,
    Table,
    Text,
    Export,
    Report,
    Image,
    Settings,
    Types,
    Associate,
    Help,
    Attach,
    Social,
}

/// Paint icon `ic` in a square of side `s` centred on `c`.
pub fn paint(p: &Painter, ic: Ic, c: Pos2, s: f32, col: Color32, accent: Color32) {
    let u = s / 24.0;
    let at = |x: f32, y: f32| pos2(c.x + (x - 12.0) * u, c.y + (y - 12.0) * u);
    let w = Stroke::new((1.6 * u).max(1.0), col);
    let wa = Stroke::new((1.8 * u).max(1.0), accent);
    let ln = |x0: f32, y0: f32, x1: f32, y1: f32, st: Stroke| {
        p.line_segment([at(x0, y0), at(x1, y1)], st);
    };
    let poly = |pts: &[(f32, f32)], st: Stroke| {
        p.add(Shape::line(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            st,
        ));
    };
    let fill = |pts: &[(f32, f32)], color: Color32| {
        p.add(Shape::convex_polygon(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            color,
            Stroke::NONE,
        ));
    };
    let ring = |x: f32, y: f32, r: f32, st: Stroke| {
        p.circle_stroke(at(x, y), r * u, st);
    };
    let dot = |x: f32, y: f32, r: f32, color: Color32| {
        p.circle_filled(at(x, y), r * u, color);
    };
    let bx = |x0: f32, y0: f32, x1: f32, y1: f32, st: Stroke| {
        p.rect_stroke(
            Rect::from_two_pos(at(x0, y0), at(x1, y1)),
            CornerRadius::same((1.5 * u) as u8),
            st,
            StrokeKind::Middle,
        );
    };
    let arc = |x: f32, y: f32, r: f32, a0: f32, a1: f32, st: Stroke| {
        let n = 20;
        let pts: Vec<Pos2> = (0..=n)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                at(x + r * a.cos(), y + r * a.sin())
            })
            .collect();
        p.add(Shape::line(pts, st));
    };
    // a small three-node graph, reused by several icons
    let mini_graph = |hl: [bool; 3]| {
        let pts = [(12.0, 5.0), (5.0, 18.0), (19.0, 18.0)];
        ln(12.0, 5.0, 5.0, 18.0, w);
        ln(12.0, 5.0, 19.0, 18.0, w);
        for (i, &(x, y)) in pts.iter().enumerate() {
            dot(x, y, 3.2, if hl[i] { accent } else { col });
        }
    };

    match ic {
        Ic::New => {
            poly(
                &[
                    (14.0, 3.0),
                    (5.0, 3.0),
                    (5.0, 21.0),
                    (19.0, 21.0),
                    (19.0, 8.0),
                    (14.0, 3.0),
                    (14.0, 8.0),
                    (19.0, 8.0),
                ],
                w,
            );
            ln(12.0, 11.0, 12.0, 18.0, wa);
            ln(8.5, 14.5, 15.5, 14.5, wa);
        }
        Ic::Open => {
            poly(
                &[
                    (3.0, 19.0),
                    (3.0, 5.0),
                    (9.0, 5.0),
                    (11.0, 7.5),
                    (19.0, 7.5),
                    (19.0, 10.0),
                ],
                w,
            );
            fill(
                &[(3.0, 19.0), (6.5, 10.5), (22.0, 10.5), (18.5, 19.0)],
                accent.gamma_multiply(0.85),
            );
        }
        Ic::Save | Ic::SaveAs => {
            poly(
                &[
                    (4.0, 4.0),
                    (16.5, 4.0),
                    (20.0, 7.5),
                    (20.0, 20.0),
                    (4.0, 20.0),
                    (4.0, 4.0),
                ],
                w,
            );
            bx(8.0, 4.0, 15.0, 9.0, w);
            p.rect_filled(
                Rect::from_two_pos(at(7.0, 13.0), at(17.0, 20.0)),
                CornerRadius::same(1),
                accent,
            );
            if ic == Ic::SaveAs {
                ln(15.0, 22.0, 22.0, 15.0, Stroke::new(2.4 * u, col));
            }
        }
        Ic::Undo | Ic::Redo => {
            // a curved arrow; Redo is the mirror image of Undo
            if ic == Ic::Undo {
                arc(12.0, 13.0, 7.0, -PI * 0.75, PI * 0.5, w);
                fill(&[(3.5, 7.5), (9.5, 4.0), (9.0, 10.5)], accent);
            } else {
                arc(12.0, 13.0, 7.0, -PI * 0.25, -PI * 1.5, w);
                fill(&[(20.5, 7.5), (14.5, 4.0), (15.0, 10.5)], accent);
            }
        }
        Ic::Copy => {
            bx(8.0, 8.0, 20.0, 21.0, w);
            poly(
                &[
                    (5.0, 16.0),
                    (4.0, 16.0),
                    (4.0, 3.0),
                    (16.0, 3.0),
                    (16.0, 5.0),
                ],
                w,
            );
            ln(11.0, 12.5, 17.0, 12.5, wa);
            ln(11.0, 16.0, 17.0, 16.0, wa);
        }
        Ic::Delete => {
            ln(4.0, 6.0, 20.0, 6.0, w);
            poly(&[(9.0, 6.0), (9.5, 3.5), (14.5, 3.5), (15.0, 6.0)], w);
            poly(&[(6.0, 6.0), (7.5, 21.0), (16.5, 21.0), (18.0, 6.0)], w);
            ln(10.0, 10.0, 10.5, 17.5, Stroke::new(1.6 * u, theme::ERR));
            ln(14.0, 10.0, 13.5, 17.5, Stroke::new(1.6 * u, theme::ERR));
        }
        Ic::Merge => {
            poly(&[(5.0, 3.0), (5.0, 8.0), (12.0, 14.0), (12.0, 21.0)], w);
            poly(&[(19.0, 3.0), (19.0, 8.0), (12.0, 14.0)], w);
            dot(12.0, 14.0, 3.0, accent);
        }
        Ic::Link => {
            dot(5.0, 17.0, 3.4, col);
            dot(19.0, 7.0, 3.4, col);
            ln(7.5, 15.0, 16.5, 9.0, wa);
            fill(&[(17.5, 8.3), (12.5, 8.0), (15.3, 12.5)], accent);
        }
        Ic::SelectAll => {
            p.add(Shape::dashed_line(
                &[
                    at(3.0, 3.0),
                    at(21.0, 3.0),
                    at(21.0, 21.0),
                    at(3.0, 21.0),
                    at(3.0, 3.0),
                ],
                w,
                3.0 * u,
                2.0 * u,
            ));
            dot(9.0, 10.0, 2.8, accent);
            dot(15.5, 9.0, 2.8, accent);
            dot(12.0, 16.0, 2.8, accent);
        }
        Ic::Invert => {
            ring(12.0, 12.0, 8.5, w);
            let pts: Vec<(f32, f32)> = (0..=16)
                .map(|i| {
                    let a = -PI / 2.0 + PI * i as f32 / 16.0;
                    (12.0 + 8.5 * a.cos(), 12.0 + 8.5 * a.sin())
                })
                .collect();
            fill(&pts, accent);
        }
        Ic::Parents => mini_graph([true, false, false]),
        Ic::Children => mini_graph([false, true, true]),
        Ic::Neighbours => mini_graph([true, true, true]),
        Ic::SameType => {
            for (x, y) in [(6.0, 7.0), (18.0, 7.0), (6.0, 17.0), (18.0, 17.0)] {
                p.rect_filled(
                    Rect::from_center_size(at(x, y), vec2(6.0 * u, 6.0 * u)),
                    CornerRadius::same(1),
                    accent,
                );
            }
            ring(12.0, 12.0, 2.5, w);
        }
        Ic::Leaves => {
            ln(12.0, 5.0, 12.0, 12.0, w);
            ln(12.0, 12.0, 5.0, 19.0, w);
            ln(12.0, 12.0, 19.0, 19.0, w);
            dot(12.0, 5.0, 2.8, col);
            dot(5.0, 19.0, 3.2, accent);
            dot(19.0, 19.0, 3.2, accent);
        }
        Ic::Bookmark => {
            fill(
                &[(6.0, 3.0), (18.0, 3.0), (18.0, 21.0), (12.0, 15.5)],
                accent,
            );
            fill(&[(6.0, 3.0), (12.0, 15.5), (6.0, 21.0)], accent);
        }
        Ic::ByType => {
            for (i, y) in [6.0, 12.0, 18.0].iter().enumerate() {
                dot(5.5, *y, 2.3, if i == 1 { accent } else { col });
                ln(10.0, *y, 20.0, *y, w);
            }
        }
        Ic::Path | Ic::ClearPath => {
            let pts = [(4.0, 18.0), (10.0, 8.0), (15.0, 15.0), (20.0, 5.0)];
            let st = if ic == Ic::Path {
                Stroke::new(2.0 * u, theme::WARN)
            } else {
                w
            };
            poly(&pts, st);
            for &(x, y) in &pts {
                dot(x, y, 2.6, if ic == Ic::Path { theme::WARN } else { col });
            }
            if ic == Ic::ClearPath {
                ln(15.0, 17.0, 21.0, 23.0, Stroke::new(2.0 * u, theme::ERR));
                ln(21.0, 17.0, 15.0, 23.0, Stroke::new(2.0 * u, theme::ERR));
            }
        }
        Ic::Fit => {
            for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let cx = 12.0 - 8.5 * sx;
                let cy = 12.0 - 8.5 * sy;
                poly(&[(cx, cy + 5.0 * sy), (cx, cy), (cx + 5.0 * sx, cy)], w);
            }
            dot(12.0, 12.0, 3.0, accent);
        }
        Ic::ZoomReset => {
            ring(10.0, 10.0, 6.5, w);
            ln(14.8, 14.8, 21.0, 21.0, Stroke::new(2.4 * u, col));
            p.text(
                at(10.0, 10.2),
                Align2::CENTER_CENTER,
                "1:1",
                FontId::proportional(6.0 * u),
                accent,
            );
        }
        Ic::Graph => {
            ln(6.0, 6.0, 18.0, 9.0, w);
            ln(6.0, 6.0, 9.0, 18.0, w);
            ln(18.0, 9.0, 9.0, 18.0, w);
            ln(18.0, 9.0, 19.0, 19.0, w);
            dot(6.0, 6.0, 2.8, accent);
            dot(18.0, 9.0, 2.8, col);
            dot(9.0, 18.0, 2.8, col);
            dot(19.0, 19.0, 2.4, col);
        }
        Ic::List | Ic::Table => {
            bx(3.0, 4.0, 21.0, 20.0, w);
            ln(3.0, 9.0, 21.0, 9.0, w);
            ln(3.0, 14.5, 21.0, 14.5, w);
            ln(9.0, 4.0, 9.0, 20.0, w);
            p.rect_filled(
                Rect::from_two_pos(at(3.0, 4.0), at(21.0, 9.0)),
                CornerRadius::same(1),
                accent.gamma_multiply(0.6),
            );
        }
        Ic::Collections => {
            for k in 0..3 {
                let o = k as f32 * 3.0;
                p.rect_filled(
                    Rect::from_two_pos(at(3.0 + o, 9.0 - o), at(15.0 + o, 21.0 - o)),
                    CornerRadius::same(2),
                    if k == 2 {
                        accent
                    } else {
                        col.gamma_multiply(0.35 + 0.25 * k as f32)
                    },
                );
            }
        }
        Ic::Eye => {
            arc(12.0, 22.0, 13.0, -PI * 0.78, -PI * 0.22, w);
            arc(12.0, 2.0, 13.0, PI * 0.22, PI * 0.78, w);
            dot(12.0, 12.0, 3.6, accent);
        }
        Ic::Organic => {
            let pts = [
                (12.0, 12.0),
                (5.0, 6.0),
                (19.0, 5.0),
                (4.0, 17.0),
                (18.0, 19.0),
                (12.0, 3.0),
            ];
            for &(x, y) in &pts[1..] {
                ln(12.0, 12.0, x, y, w);
            }
            for &(x, y) in &pts[1..] {
                dot(x, y, 2.4, col);
            }
            dot(12.0, 12.0, 3.4, accent);
        }
        Ic::Tree => {
            ln(12.0, 5.0, 6.0, 12.0, w);
            ln(12.0, 5.0, 18.0, 12.0, w);
            ln(6.0, 12.0, 3.5, 19.0, w);
            ln(6.0, 12.0, 8.5, 19.0, w);
            ln(18.0, 12.0, 18.0, 19.0, w);
            dot(12.0, 5.0, 3.0, accent);
            for (x, y) in [
                (6.0, 12.0),
                (18.0, 12.0),
                (3.5, 19.0),
                (8.5, 19.0),
                (18.0, 19.0),
            ] {
                dot(x, y, 2.3, col);
            }
        }
        Ic::Circle => {
            ring(
                12.0,
                12.0,
                8.0,
                Stroke::new(1.0 * u, col.gamma_multiply(0.5)),
            );
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU - PI / 2.0;
                dot(
                    12.0 + 8.0 * a.cos(),
                    12.0 + 8.0 * a.sin(),
                    2.3,
                    if i == 0 { accent } else { col },
                );
            }
        }
        Ic::Block => {
            for row in 0..3 {
                for k in 0..3 {
                    let color = if row == 0 { accent } else { col };
                    dot(6.0 + k as f32 * 6.0, 6.0 + row as f32 * 6.0, 2.2, color);
                }
            }
        }
        Ic::Central => {
            ring(
                12.0,
                12.0,
                8.5,
                Stroke::new(1.0 * u, col.gamma_multiply(0.5)),
            );
            ring(
                12.0,
                12.0,
                4.5,
                Stroke::new(1.0 * u, col.gamma_multiply(0.5)),
            );
            dot(12.0, 12.0, 2.8, accent);
            for (x, y) in [
                (12.0, 3.5),
                (20.5, 12.0),
                (4.0, 15.0),
                (14.0, 16.0),
                (8.5, 9.0),
            ] {
                dot(x, y, 2.0, col);
            }
        }
        Ic::Run => {
            fill(&[(7.0, 4.0), (20.0, 12.0), (7.0, 20.0)], accent);
        }
        Ic::Machine => {
            gear(p, &at, u, col, 8.5, 6.5);
            fill(&[(10.0, 8.5), (15.5, 12.0), (10.0, 15.5)], accent);
        }
        Ic::Manage => {
            for (i, y) in [6.0, 12.0, 18.0].iter().enumerate() {
                ln(4.0, *y, 20.0, *y, w);
                let x = [8.0, 15.0, 11.0][i];
                p.circle(at(x, *y), 2.4 * u, accent, Stroke::new(1.0_f32, col));
            }
        }
        Ic::Script => {
            bx(3.0, 4.0, 21.0, 20.0, w);
            poly(&[(7.0, 9.0), (10.0, 12.0), (7.0, 15.0)], wa);
            ln(12.0, 15.0, 17.0, 15.0, w);
        }
        Ic::Stop => {
            p.rect_filled(
                Rect::from_two_pos(at(5.0, 5.0), at(19.0, 19.0)),
                CornerRadius::same(2),
                theme::ERR,
            );
        }
        Ic::Import | Ic::Export => {
            poly(&[(4.0, 14.0), (4.0, 20.0), (20.0, 20.0), (20.0, 14.0)], w);
            if ic == Ic::Import {
                ln(12.0, 3.0, 12.0, 14.0, wa);
                fill(&[(7.5, 10.0), (16.5, 10.0), (12.0, 15.5)], accent);
            } else {
                ln(12.0, 16.0, 12.0, 6.0, wa);
                fill(&[(7.5, 8.0), (16.5, 8.0), (12.0, 2.5)], accent);
            }
        }
        Ic::Text => {
            ln(5.0, 5.0, 19.0, 5.0, Stroke::new(2.4 * u, accent));
            ln(12.0, 5.0, 12.0, 19.0, Stroke::new(2.4 * u, accent));
            ln(8.0, 19.0, 16.0, 19.0, w);
        }
        Ic::Report => {
            poly(
                &[
                    (14.0, 3.0),
                    (5.0, 3.0),
                    (5.0, 21.0),
                    (19.0, 21.0),
                    (19.0, 8.0),
                    (14.0, 3.0),
                    (14.0, 8.0),
                    (19.0, 8.0),
                ],
                w,
            );
            for (k, h) in [4.0, 7.0, 5.5].iter().enumerate() {
                let x = 8.0 + k as f32 * 3.5;
                p.rect_filled(
                    Rect::from_two_pos(at(x, 18.5 - h), at(x + 2.2, 18.5)),
                    CornerRadius::ZERO,
                    accent,
                );
            }
        }
        Ic::Image => {
            bx(3.0, 5.0, 21.0, 19.0, w);
            dot(16.0, 9.5, 1.8, accent);
            fill(&[(4.0, 18.0), (9.5, 11.0), (14.0, 18.0)], accent);
            fill(
                &[(11.0, 18.0), (15.5, 13.5), (20.0, 18.0)],
                accent.gamma_multiply(0.6),
            );
        }
        Ic::Settings => {
            gear(p, &at, u, col, 9.0, 7.0);
            dot(12.0, 12.0, 3.0, accent);
        }
        Ic::Types => {
            dot(7.0, 7.0, 4.0, accent);
            p.rect_filled(
                Rect::from_center_size(at(17.0, 7.0), vec2(8.0 * u, 8.0 * u)),
                CornerRadius::same(1),
                col,
            );
            fill(&[(7.0, 13.0), (11.5, 21.0), (2.5, 21.0)], col);
            ln(17.0, 13.5, 17.0, 20.5, wa);
            ln(13.5, 17.0, 20.5, 17.0, wa);
        }
        Ic::Associate => {
            poly(
                &[
                    (14.0, 3.0),
                    (5.0, 3.0),
                    (5.0, 21.0),
                    (19.0, 21.0),
                    (19.0, 8.0),
                    (14.0, 3.0),
                    (14.0, 8.0),
                    (19.0, 8.0),
                ],
                w,
            );
            dot(12.0, 14.5, 3.5, accent);
        }
        Ic::Attach => {
            // paper clip
            ln(8.0, 7.0, 8.0, 17.0, w);
            arc(11.0, 17.0, 3.0, 0.0, PI, w);
            ln(14.0, 17.0, 14.0, 6.0, w);
            arc(16.5, 6.0, 2.5, PI, TAU, w);
            ln(19.0, 6.0, 19.0, 15.0, w);
            ln(17.0, 19.5, 23.0, 19.5, wa);
            ln(20.0, 16.5, 20.0, 22.5, wa);
        }
        Ic::Social => {
            // connected people: three linked dots
            ln(17.0, 5.5, 6.5, 12.0, w);
            ln(6.5, 12.0, 17.0, 18.5, w);
            dot(17.0, 5.5, 3.3, accent);
            dot(6.5, 12.0, 3.3, col);
            dot(17.0, 18.5, 3.3, accent);
        }
        Ic::Help => {
            ring(12.0, 12.0, 9.0, w);
            p.text(
                at(12.0, 12.3),
                Align2::CENTER_CENTER,
                "?",
                FontId::proportional(13.0 * u),
                accent,
            );
        }
    }
}

fn gear(p: &Painter, at: &impl Fn(f32, f32) -> Pos2, u: f32, col: Color32, outer: f32, inner: f32) {
    let n = 32;
    let pts: Vec<Pos2> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU;
            let r = if (i / 2) % 2 == 0 { outer } else { inner };
            at(12.0 + r * a.cos(), 12.0 + r * a.sin())
        })
        .collect();
    p.add(Shape::closed_line(
        pts,
        Stroke::new((1.6 * u).max(1.0), col),
    ));
}

fn colors(ui: &Ui) -> (Color32, Color32) {
    (ui.visuals().text_color(), theme::accent())
}

/// Hover/pressed background for a ribbon button.
fn button_bg(ui: &Ui, rect: Rect, resp: &Response, open: bool) {
    let v = ui.visuals();
    let fill = if resp.is_pointer_button_down_on() || open {
        Some(v.widgets.active.weak_bg_fill)
    } else if resp.hovered() {
        Some(v.widgets.hovered.weak_bg_fill)
    } else {
        None
    };
    if let Some(f) = fill {
        ui.painter().rect_filled(rect, CornerRadius::same(4), f);
    }
}

/// Large button: icon on top, label underneath.
pub fn big(ui: &mut Ui, ic: Ic, label: &str, enabled: bool, open: bool) -> Response {
    big_impl(ui, ic, label, enabled, open, false)
}

fn big_impl(ui: &mut Ui, ic: Ic, label: &str, enabled: bool, open: bool, arrow: bool) -> Response {
    let font = TextStyle::Small.resolve(ui.style());
    let (fg, accent) = colors(ui);
    let (fg, accent) = if enabled {
        (fg, accent)
    } else {
        (fg.gamma_multiply(0.35), accent.gamma_multiply(0.35))
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let arrow_w = if arrow { 9.0 } else { 0.0 };
    let width = (galley.size().x + arrow_w + 12.0).max(48.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 58.0), sense);
    if ui.is_rect_visible(rect) {
        button_bg(ui, rect, &resp, open);
        paint(
            ui.painter(),
            ic,
            pos2(rect.center().x, rect.top() + 19.0),
            26.0,
            fg,
            accent,
        );
        let text_pos = pos2(
            rect.center().x - (galley.size().x + arrow_w) / 2.0,
            rect.bottom() - galley.size().y - 5.0,
        );
        if arrow {
            // small down-pointing triangle after the label
            let ax = text_pos.x + galley.size().x + 5.0;
            let ay = text_pos.y + galley.size().y / 2.0;
            ui.painter().add(Shape::convex_polygon(
                vec![
                    pos2(ax - 3.0, ay - 1.5),
                    pos2(ax + 3.0, ay - 1.5),
                    pos2(ax, ay + 2.0),
                ],
                fg,
                Stroke::NONE,
            ));
        }
        ui.painter().galley(text_pos, galley, fg);
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Small button: icon left, label right. Stack three in a column.
pub fn small(ui: &mut Ui, ic: Ic, label: &str, enabled: bool) -> Response {
    let font = TextStyle::Body.resolve(ui.style());
    let font = FontId::new(font.size - 1.0, font.family);
    let (fg, accent) = colors(ui);
    let (fg, accent) = if enabled {
        (fg, accent)
    } else {
        (fg.gamma_multiply(0.35), accent.gamma_multiply(0.35))
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 30.0, 22.0), sense);
    if ui.is_rect_visible(rect) {
        button_bg(ui, rect, &resp, false);
        paint(
            ui.painter(),
            ic,
            pos2(rect.left() + 12.0, rect.center().y),
            15.0,
            fg,
            accent,
        );
        ui.painter().galley(
            pos2(rect.left() + 24.0, rect.center().y - galley.size().y / 2.0),
            galley,
            fg,
        );
    }
    resp
}

/// Small toggle: like [`small`], with a check box in place of the icon.
pub fn toggle(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    let font = TextStyle::Body.resolve(ui.style());
    let font = FontId::new(font.size - 1.0, font.family);
    let (fg, accent) = colors(ui);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let (rect, mut resp) =
        ui.allocate_exact_size(vec2(galley.size().x + 30.0, 22.0), Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        button_bg(ui, rect, &resp, false);
        let b = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(12.0, 12.0));
        if *value {
            ui.painter().rect_filled(b, CornerRadius::same(3), accent);
            ui.painter().add(Shape::line(
                vec![
                    b.left_center() + vec2(2.5, 0.0),
                    pos2(b.center().x - 1.0, b.bottom() - 3.0),
                    b.right_top() + vec2(-2.5, 3.0),
                ],
                Stroke::new(1.8_f32, Color32::WHITE),
            ));
        } else {
            ui.painter().rect_stroke(
                b,
                CornerRadius::same(3),
                Stroke::new(1.2_f32, fg.gamma_multiply(0.7)),
                StrokeKind::Inside,
            );
        }
        ui.painter().galley(
            pos2(rect.left() + 24.0, rect.center().y - galley.size().y / 2.0),
            galley,
            fg,
        );
    }
    resp
}

/// A labelled group of ribbon buttons, followed by a thin divider.
pub fn group<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let r = ui
        .vertical(|ui| {
            let inner = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
                    ui.set_min_height(66.0);
                    add(ui)
                })
                .inner;
            let w = ui.min_rect().width();
            let (rect, _) = ui.allocate_exact_size(vec2(w.max(40.0), 14.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                title,
                FontId::new(10.5, TextStyle::Small.resolve(ui.style()).family),
                ui.visuals().weak_text_color(),
            );
            inner
        })
        .inner;
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 80.0), Sense::hover());
    ui.painter().line_segment(
        [
            pos2(rect.center().x, rect.top() + 4.0),
            pos2(rect.center().x, rect.bottom() - 4.0),
        ],
        Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color),
    );
    r
}

/// A column of stacked small buttons inside a group.
pub fn column<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        add(ui)
    })
    .inner
}

/// A ribbon tab header. Returns true when clicked.
pub fn tab(ui: &mut Ui, label: &str, selected: bool) -> bool {
    let font = TextStyle::Body.resolve(ui.style());
    let (fg, accent) = colors(ui);
    let col = if selected { fg } else { fg.gamma_multiply(0.7) };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, col);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, 26.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if selected {
            ui.painter().rect_filled(
                rect,
                CornerRadius {
                    nw: 5,
                    ne: 5,
                    sw: 0,
                    se: 0,
                },
                ui.visuals().faint_bg_color,
            );
            ui.painter().line_segment(
                [
                    rect.left_bottom() + vec2(6.0, -1.0),
                    rect.right_bottom() + vec2(-6.0, -1.0),
                ],
                Stroke::new(2.0_f32, accent),
            );
        } else if resp.hovered() {
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(5),
                ui.visuals().widgets.hovered.weak_bg_fill,
            );
        }
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, col);
    }
    resp.clicked()
}

/// A scrolling list inside a drop-down (each needs its own id).
pub fn scroll_list<R>(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::ScrollArea::vertical()
        .id_salt(("ribbon_list", id))
        .max_height(440.0)
        .show(ui, add)
        .inner
}

/// Id of a ribbon drop-down, so it can also be opened from elsewhere (e.g. a context menu).
pub fn dropdown_id(id: &str) -> egui::Id {
    egui::Id::new(("ribbon_dd", id))
}

/// Large button that opens a drop-down panel underneath.
/// `add` returns true when the panel should close (an item was picked).
pub fn dropdown(
    ui: &mut Ui,
    id: &str,
    ic: Ic,
    label: &str,
    enabled: bool,
    add: impl FnOnce(&mut Ui) -> bool,
) {
    let popup_id = dropdown_id(id);
    let open = ui.memory(|m| m.is_popup_open(popup_id));
    let resp = big_impl(ui, ic, label, enabled, open, true);
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup_id));
    }
    let mut close = false;
    egui::popup_below_widget(
        ui,
        popup_id,
        &resp,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(220.0);
            close = add(ui);
        },
    );
    if close {
        ui.memory_mut(|m| m.close_popup());
    }
}
