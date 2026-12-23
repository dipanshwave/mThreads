//! Flat vector icons for entity types, drawn with egui shapes (no image files).
//!
//! Every icon fits a square of side `s` centred on `c`. `col` is the entity type's colour
//! and `detail` the colour used for cut-outs and inner lines (usually white).
//! Types without a dedicated icon (including custom types) get a rounded tile with
//! the type's short glyph.

use eframe::egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke,
};
use std::f32::consts::{PI, TAU};

#[allow(clippy::too_many_arguments)]
pub fn draw(
    p: &Painter,
    etype: &str,
    glyph: &str,
    c: Pos2,
    s: f32,
    col: Color32,
    detail: Color32,
    mono: bool,
) {
    let u = s / 24.0; // icons are designed on a 24x24 grid
    let at = |x: f32, y: f32| pos2(c.x + (x - 12.0) * u, c.y + (y - 12.0) * u);
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_two_pos(at(x0, y0), at(x1, y1));
    let line = |w: f32, color: Color32| Stroke::new((w * u).max(1.0), color);
    let font = |size: f32| {
        if mono {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        }
    };
    let badge = |text: &str| {
        // small label in the bottom-right corner to tell related icons apart
        let fs = (6.5 * u).max(7.0);
        let g = p.layout_no_wrap(text.to_string(), font(fs).clone(), detail);
        let r = Align2::RIGHT_BOTTOM.anchor_size(at(24.5, 24.5), g.size() + vec2(4.0, 1.0));
        p.rect(
            r,
            CornerRadius::same(3),
            col,
            Stroke::new(1.0_f32, detail),
            eframe::egui::StrokeKind::Middle,
        );
        p.galley(r.min + vec2(2.0, 0.5), g, detail);
    };

    match etype {
        "Person" | "Alias" => {
            p.circle_filled(at(12.0, 7.5), 4.8 * u, col);
            body(p, &at, u, col);
            if etype == "Alias" {
                // mask across the eyes
                p.rect_filled(rect(6.5, 6.0, 17.5, 8.6), CornerRadius::same(2), detail);
                p.rect_filled(
                    rect(7.5, 6.6, 16.5, 8.0),
                    CornerRadius::same(2),
                    col.gamma_multiply(0.6),
                );
            }
        }
        "Organization" => {
            p.rect_filled(
                rect(4.0, 3.0, 20.0, 22.0),
                CornerRadius::same((1.5 * u) as u8),
                col,
            );
            for row in 0..4 {
                for k in 0..3 {
                    let x = 6.5 + k as f32 * 4.2;
                    let y = 5.5 + row as f32 * 3.6;
                    p.rect_filled(rect(x, y, x + 2.4, y + 2.0), CornerRadius::ZERO, detail);
                }
            }
            p.rect_filled(rect(10.3, 18.0, 13.7, 22.0), CornerRadius::ZERO, detail);
        }
        "Location" => {
            // map pin: circle with a point underneath
            p.add(Shape::convex_polygon(
                vec![at(4.9, 11.8), at(19.1, 11.8), at(12.0, 23.0)],
                col,
                Stroke::NONE,
            ));
            p.circle_filled(at(12.0, 9.0), 7.5 * u, col);
            p.circle_filled(at(12.0, 9.0), 3.0 * u, detail);
        }
        "Domain" | "DNSName" => {
            globe(p, &at, u, col, detail);
            if etype == "DNSName" {
                badge("sub");
            }
        }
        "Website" => {
            p.rect_filled(
                rect(2.0, 4.0, 22.0, 20.0),
                CornerRadius::same((2.0 * u) as u8),
                col,
            );
            p.rect_filled(rect(3.5, 8.0, 20.5, 18.5), CornerRadius::same(1), detail);
            for k in 0..3 {
                p.circle_filled(at(4.5 + k as f32 * 2.2, 6.0), 0.8 * u, detail);
            }
            p.rect_filled(
                rect(5.5, 10.0, 13.0, 12.0),
                CornerRadius::ZERO,
                col.gamma_multiply(0.7),
            );
            p.rect_filled(
                rect(5.5, 13.5, 18.5, 14.5),
                CornerRadius::ZERO,
                col.gamma_multiply(0.45),
            );
            p.rect_filled(
                rect(5.5, 15.8, 16.0, 16.8),
                CornerRadius::ZERO,
                col.gamma_multiply(0.45),
            );
        }
        "URL" => {
            // two chain links
            let w = line(2.6, col);
            p.add(Shape::rect_stroke(
                rect(2.5, 8.5, 13.5, 15.5),
                CornerRadius::same((3.5 * u) as u8),
                w,
                eframe::egui::StrokeKind::Middle,
            ));
            p.add(Shape::rect_stroke(
                rect(10.5, 8.5, 21.5, 15.5),
                CornerRadius::same((3.5 * u) as u8),
                w,
                eframe::egui::StrokeKind::Middle,
            ));
        }
        "MXRecord" | "NSRecord" => {
            server(p, &rect, &at, u, col, detail);
            badge(if etype == "MXRecord" { "MX" } else { "NS" });
        }
        "IPv4" | "IPv6" => {
            p.rect_filled(
                rect(2.0, 3.5, 22.0, 17.0),
                CornerRadius::same((2.0 * u) as u8),
                col,
            );
            p.rect_filled(rect(3.8, 5.3, 20.2, 15.2), CornerRadius::same(1), detail);
            p.rect_filled(rect(10.5, 17.0, 13.5, 20.0), CornerRadius::ZERO, col);
            p.rect_filled(rect(7.0, 20.0, 17.0, 21.8), CornerRadius::same(1), col);
            p.text(
                at(12.0, 10.3),
                Align2::CENTER_CENTER,
                if etype == "IPv4" { "IPv4" } else { "IPv6" },
                font(5.0 * u).clone(),
                col,
            );
        }
        "Netblock" => {
            // a block of addresses: grid of cells
            p.rect_filled(
                rect(2.5, 4.0, 21.5, 20.0),
                CornerRadius::same((2.0 * u) as u8),
                col,
            );
            for row in 0..3 {
                for k in 0..4 {
                    let x = 4.5 + k as f32 * 4.3;
                    let y = 6.0 + row as f32 * 4.6;
                    p.rect_filled(rect(x, y, x + 3.0, y + 3.2), CornerRadius::same(1), detail);
                }
            }
        }
        "AS" => {
            // network hub: centre node connected to four others
            let hub = at(12.0, 12.0);
            for (x, y) in [(4.0, 5.0), (20.0, 5.0), (4.0, 19.0), (20.0, 19.0)] {
                p.line_segment([hub, at(x, y)], line(2.0, col));
                p.circle_filled(at(x, y), 3.0 * u, col);
            }
            p.circle_filled(hub, 4.8 * u, col);
            p.circle_filled(hub, 2.0 * u, detail);
        }
        "Port" => {
            // network socket
            p.rect_filled(
                rect(3.0, 3.0, 21.0, 21.0),
                CornerRadius::same((3.0 * u) as u8),
                col,
            );
            let hole = vec![at(6.5, 9.0), at(17.5, 9.0), at(17.5, 17.5), at(6.5, 17.5)];
            p.add(Shape::convex_polygon(hole, detail, Stroke::NONE));
            p.rect_filled(rect(9.5, 6.5, 14.5, 9.0), CornerRadius::ZERO, detail);
            for k in 0..4 {
                let x = 8.3 + k as f32 * 2.3;
                p.rect_filled(rect(x, 9.0, x + 1.0, 11.5), CornerRadius::ZERO, col);
            }
        }
        "Technology" => {
            // gear
            let teeth = 8;
            let mut pts = vec![];
            for i in 0..teeth * 4 {
                let a = i as f32 / (teeth * 4) as f32 * TAU;
                let r = if (i / 2) % 2 == 0 { 10.0 } else { 7.6 };
                pts.push(at(12.0 + r * a.cos(), 12.0 + r * a.sin()));
            }
            // fill the gear as a ring of triangles from the centre (the outline is not convex)
            for i in 0..pts.len() {
                let j = (i + 1) % pts.len();
                p.add(Shape::convex_polygon(
                    vec![at(12.0, 12.0), pts[i], pts[j]],
                    col,
                    Stroke::new(0.5_f32, col),
                ));
            }
            p.circle_filled(at(12.0, 12.0), 3.4 * u, detail);
        }
        "EmailAddress" => {
            let r = rect(2.0, 5.0, 22.0, 19.0);
            p.rect_filled(r, CornerRadius::same((2.0 * u) as u8), col);
            p.line_segment([at(3.0, 6.5), at(12.0, 13.0)], line(1.8, detail));
            p.line_segment([at(21.0, 6.5), at(12.0, 13.0)], line(1.8, detail));
        }
        "PhoneNumber" => {
            p.rect_filled(
                rect(6.5, 2.0, 17.5, 22.0),
                CornerRadius::same((2.5 * u) as u8),
                col,
            );
            p.rect_filled(rect(8.0, 4.5, 16.0, 17.5), CornerRadius::same(1), detail);
            p.circle_filled(at(12.0, 19.8), 1.1 * u, detail);
        }
        "SocialProfile" => {
            bubble(p, &rect, &at, u, col);
            p.circle_filled(at(12.0, 8.2), 2.6 * u, detail);
            p.add(Shape::convex_polygon(
                vec![at(7.0, 15.0), at(8.5, 12.3), at(15.5, 12.3), at(17.0, 15.0)],
                detail,
                Stroke::NONE,
            ));
        }
        "Hashtag" => {
            bubble(p, &rect, &at, u, col);
            hash_mark(p, &at, u, detail, 9.5);
        }
        "Image" => {
            p.rect_filled(
                rect(2.0, 4.0, 22.0, 20.0),
                CornerRadius::same((2.0 * u) as u8),
                col,
            );
            p.rect_filled(rect(3.8, 5.8, 20.2, 18.2), CornerRadius::same(1), detail);
            p.circle_filled(at(16.5, 9.5), 1.8 * u, col);
            p.add(Shape::convex_polygon(
                vec![at(3.8, 18.2), at(9.5, 10.5), at(15.0, 18.2)],
                col,
                Stroke::NONE,
            ));
            p.add(Shape::convex_polygon(
                vec![at(11.0, 18.2), at(15.5, 13.0), at(20.2, 18.2)],
                col.gamma_multiply(0.7),
                Stroke::NONE,
            ));
        }
        "Video" => {
            // film frame with sprocket holes and a play button
            p.rect_filled(
                rect(2.0, 4.0, 22.0, 20.0),
                CornerRadius::same((2.0 * u) as u8),
                col,
            );
            for k in 0..5 {
                let x = 3.6 + k as f32 * 3.9;
                p.rect_filled(rect(x, 5.2, x + 1.8, 6.8), CornerRadius::ZERO, detail);
                p.rect_filled(rect(x, 17.2, x + 1.8, 18.8), CornerRadius::ZERO, detail);
            }
            p.add(Shape::convex_polygon(
                vec![at(9.5, 8.5), at(16.0, 12.0), at(9.5, 15.5)],
                detail,
                Stroke::NONE,
            ));
        }
        "Document" | "Phrase" => {
            if etype == "Document" {
                p.add(Shape::convex_polygon(
                    vec![
                        at(5.0, 2.0),
                        at(14.5, 2.0),
                        at(19.0, 6.5),
                        at(19.0, 22.0),
                        at(5.0, 22.0),
                    ],
                    col,
                    Stroke::NONE,
                ));
                p.add(Shape::convex_polygon(
                    vec![at(14.5, 2.0), at(19.0, 6.5), at(14.5, 6.5)],
                    detail,
                    Stroke::NONE,
                ));
                for k in 0..4 {
                    let y = 10.0 + k as f32 * 3.0;
                    p.rect_filled(
                        rect(7.5, y, if k == 3 { 13.0 } else { 16.5 }, y + 1.2),
                        CornerRadius::ZERO,
                        detail,
                    );
                }
            } else {
                bubble(p, &rect, &at, u, col);
                p.text(
                    at(12.0, 11.5),
                    Align2::CENTER_CENTER,
                    "\u{201C}\u{201D}",
                    font(11.0 * u).clone(),
                    detail,
                );
            }
        }
        "CVE" => {
            // shield with an exclamation mark
            let mut pts = vec![at(12.0, 2.0), at(20.5, 5.0), at(20.5, 11.0)];
            for i in 0..=8 {
                let a = i as f32 / 8.0 * PI;
                pts.push(at(12.0 + 8.5 * a.cos(), 11.0 + 11.0 * a.sin()));
            }
            pts.push(at(3.5, 5.0));
            p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
            p.rect_filled(rect(10.8, 6.5, 13.2, 14.5), CornerRadius::same(1), detail);
            p.circle_filled(at(12.0, 17.3), 1.4 * u, detail);
        }
        "Hash" => {
            let pts: Vec<Pos2> = (0..6)
                .map(|i| {
                    let a = i as f32 / 6.0 * TAU + PI / 6.0;
                    at(12.0 + 10.5 * a.cos(), 12.0 + 10.5 * a.sin())
                })
                .collect();
            p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
            hash_mark(p, &at, u, detail, 12.0);
        }
        "CryptoWallet" => {
            p.circle_filled(at(12.0, 12.0), 10.5 * u, col);
            p.circle_stroke(at(12.0, 12.0), 8.0 * u, line(1.2, detail));
            p.text(
                at(12.0, 12.2),
                Align2::CENTER_CENTER,
                "B",
                font(11.0 * u).clone(),
                detail,
            );
            p.line_segment([at(11.0, 4.8), at(11.0, 19.4)], line(1.0, detail));
            p.line_segment([at(13.2, 4.8), at(13.2, 19.4)], line(1.0, detail));
        }
        _ => {
            // generic tile with the type's glyph
            p.rect_filled(
                rect(2.0, 2.0, 22.0, 22.0),
                CornerRadius::same((4.0 * u) as u8),
                col,
            );
            let n = glyph.chars().count().max(2) as f32;
            p.text(
                c,
                Align2::CENTER_CENTER,
                glyph,
                font((13.0 * u) / (n / 2.0).sqrt()).clone(),
                detail,
            );
        }
    }
}

/// Head-and-shoulders body for the person icon.
fn body(p: &Painter, at: &impl Fn(f32, f32) -> Pos2, u: f32, col: Color32) {
    let mut pts = vec![at(2.5, 23.0)];
    for i in 0..=12 {
        let a = PI + i as f32 / 12.0 * PI;
        pts.push(at(12.0 + 9.5 * a.cos(), 22.0 + 8.5 * a.sin()));
    }
    pts.push(at(21.5, 23.0));
    p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
    let _ = u;
}

fn globe(p: &Painter, at: &impl Fn(f32, f32) -> Pos2, u: f32, col: Color32, detail: Color32) {
    let c = at(12.0, 12.0);
    let r = 10.5 * u;
    p.circle_filled(c, r, col);
    let w = Stroke::new((1.3 * u).max(1.0), detail);
    // meridian ellipse and parallels
    let ell: Vec<Pos2> = (0..32)
        .map(|i| {
            let a = i as f32 / 32.0 * TAU;
            at(12.0 + 4.6 * a.cos(), 12.0 + 10.5 * a.sin())
        })
        .collect();
    p.add(Shape::closed_line(ell, w));
    p.line_segment([at(12.0, 1.5), at(12.0, 22.5)], w);
    p.line_segment([at(1.5, 12.0), at(22.5, 12.0)], w);
    p.line_segment([at(3.3, 6.8), at(20.7, 6.8)], w);
    p.line_segment([at(3.3, 17.2), at(20.7, 17.2)], w);
}

fn server(
    p: &Painter,
    rect: &impl Fn(f32, f32, f32, f32) -> Rect,
    at: &impl Fn(f32, f32) -> Pos2,
    u: f32,
    col: Color32,
    detail: Color32,
) {
    for k in 0..3 {
        let y = 3.0 + k as f32 * 6.5;
        p.rect_filled(
            rect(3.0, y, 21.0, y + 5.3),
            CornerRadius::same((1.5 * u) as u8),
            col,
        );
        p.circle_filled(at(6.2, y + 2.65), 1.0 * u, detail);
        p.rect_filled(
            rect(10.0, y + 2.0, 18.0, y + 3.2),
            CornerRadius::ZERO,
            detail,
        );
    }
}

fn bubble(
    p: &Painter,
    rect: &impl Fn(f32, f32, f32, f32) -> Rect,
    at: &impl Fn(f32, f32) -> Pos2,
    u: f32,
    col: Color32,
) {
    p.rect_filled(
        rect(2.0, 3.0, 22.0, 17.5),
        CornerRadius::same((3.5 * u) as u8),
        col,
    );
    p.add(Shape::convex_polygon(
        vec![at(6.0, 17.0), at(11.0, 17.0), at(6.0, 22.0)],
        col,
        Stroke::NONE,
    ));
}

fn hash_mark(p: &Painter, at: &impl Fn(f32, f32) -> Pos2, u: f32, col: Color32, cy: f32) {
    let w = Stroke::new((1.8 * u).max(1.0), col);
    let d = cy - 12.0;
    p.line_segment([at(10.0, 6.5 + d), at(9.0, 17.5 + d)], w);
    p.line_segment([at(15.0, 6.5 + d), at(14.0, 17.5 + d)], w);
    p.line_segment([at(6.5, 10.0 + d), at(17.5, 10.0 + d)], w);
    p.line_segment([at(6.0, 14.0 + d), at(17.0, 14.0 + d)], w);
}
