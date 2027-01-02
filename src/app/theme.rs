//! Look and feel: colours, spacing, rounding and text sizes for the whole UI.

use eframe::egui::{
    self, epaint::Shadow, style::Selection, Color32, CornerRadius, FontFamily, FontId, Margin,
    Stroke, TextStyle, Visuals,
};

pub use crate::settings::Theme;
use std::sync::atomic::{AtomicU8, Ordering};

pub const OK: Color32 = Color32::from_rgb(74, 196, 128);
pub const WARN: Color32 = Color32::from_rgb(245, 166, 35);
pub const ERR: Color32 = Color32::from_rgb(240, 98, 98);

/// The theme last passed to [`apply`], so colour helpers can follow it.
static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn current() -> Theme {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Theme::Light,
        2 => Theme::Hacker,
        _ => Theme::Dark,
    }
}

/// Main accent colour: blue (matches the logo), or terminal green in the Hacker theme.
pub fn accent() -> Color32 {
    match current() {
        Theme::Hacker => Color32::from_rgb(0, 230, 90),
        _ => Color32::from_rgb(59, 130, 246),
    }
}

/// Lighter accent for text and highlights.
pub fn accent_soft() -> Color32 {
    match current() {
        Theme::Hacker => Color32::from_rgb(120, 255, 160),
        _ => Color32::from_rgb(96, 165, 250),
    }
}

/// Colours used when painting the graph canvas.
pub struct CanvasColors {
    pub bg: Color32,
    pub grid: Color32,
    pub edge: Color32,
    pub edge_dim: Color32,
    pub label: Color32,
    pub label_bg: Color32,
    pub select: Color32,
    pub hover: Color32,
    pub node_outline: Color32,
}

pub fn canvas(theme: Theme) -> CanvasColors {
    match theme {
        Theme::Dark => CanvasColors {
            bg: Color32::from_rgb(13, 17, 23),
            grid: Color32::from_rgb(33, 40, 51),
            edge: Color32::from_rgba_unmultiplied(139, 152, 173, 120),
            edge_dim: Color32::from_rgba_unmultiplied(139, 152, 173, 28),
            label: Color32::from_rgb(201, 209, 217),
            label_bg: Color32::from_rgba_unmultiplied(13, 17, 23, 200),
            select: Color32::WHITE,
            hover: Color32::from_white_alpha(200),
            node_outline: Color32::from_black_alpha(90),
        },
        Theme::Light => CanvasColors {
            bg: Color32::from_rgb(250, 251, 253),
            grid: Color32::from_rgb(220, 225, 232),
            edge: Color32::from_rgba_unmultiplied(90, 104, 125, 140),
            edge_dim: Color32::from_rgba_unmultiplied(90, 104, 125, 70),
            label: Color32::from_rgb(36, 41, 47),
            label_bg: Color32::from_rgba_unmultiplied(250, 251, 253, 215),
            select: Color32::from_rgb(29, 78, 216),
            hover: Color32::from_black_alpha(150),
            node_outline: Color32::from_black_alpha(60),
        },
        Theme::Hacker => CanvasColors {
            bg: Color32::from_rgb(3, 7, 4),
            grid: Color32::from_rgb(18, 42, 24),
            edge: Color32::from_rgba_unmultiplied(0, 200, 80, 120),
            edge_dim: Color32::from_rgba_unmultiplied(0, 200, 80, 26),
            label: Color32::from_rgb(110, 240, 140),
            label_bg: Color32::from_rgba_unmultiplied(3, 7, 4, 210),
            select: Color32::from_rgb(200, 255, 215),
            hover: Color32::from_rgb(120, 255, 160),
            node_outline: Color32::from_rgb(0, 200, 80),
        },
    }
}

/// Apply the mThreads theme to the whole app.
pub fn apply(ctx: &egui::Context, theme: Theme) {
    CURRENT.store(
        match theme {
            Theme::Dark => 0,
            Theme::Light => 1,
            Theme::Hacker => 2,
        },
        Ordering::Relaxed,
    );
    let mut v = if theme.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let accent = accent();
    let radius = if theme == Theme::Hacker { 2 } else { 6 };
    match theme {
        Theme::Dark => {
            let panel = Color32::from_rgb(22, 27, 34);
            v.panel_fill = panel;
            v.window_fill = Color32::from_rgb(24, 30, 38);
            v.extreme_bg_color = Color32::from_rgb(13, 17, 23);
            v.faint_bg_color = Color32::from_rgb(28, 34, 43);
            v.code_bg_color = Color32::from_rgb(30, 36, 46);
            v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(48, 56, 68));
            let w = &mut v.widgets;
            w.noninteractive.bg_fill = panel;
            w.noninteractive.weak_bg_fill = panel;
            w.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(40, 47, 58));
            w.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(201, 209, 217));
            w.inactive.bg_fill = Color32::from_rgb(36, 43, 54);
            w.inactive.weak_bg_fill = Color32::from_rgb(33, 40, 50);
            w.inactive.bg_stroke = Stroke::NONE;
            w.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(214, 221, 229));
            w.hovered.bg_fill = Color32::from_rgb(45, 54, 68);
            w.hovered.weak_bg_fill = Color32::from_rgb(45, 54, 68);
            w.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(70, 84, 104));
            w.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
            w.active.bg_fill = Color32::from_rgb(52, 64, 82);
            w.active.weak_bg_fill = Color32::from_rgb(52, 64, 82);
            w.active.bg_stroke = Stroke::new(1.0_f32, accent);
            w.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
            w.open.bg_fill = Color32::from_rgb(36, 43, 54);
            w.open.weak_bg_fill = Color32::from_rgb(36, 43, 54);
            v.selection = Selection {
                bg_fill: Color32::from_rgb(31, 78, 160),
                stroke: Stroke::new(1.0_f32, Color32::from_rgb(191, 219, 254)),
            };
            v.hyperlink_color = accent_soft();
            v.window_shadow = Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: Color32::from_black_alpha(120),
            };
            v.popup_shadow = Shadow {
                offset: [0, 4],
                blur: 14,
                spread: 0,
                color: Color32::from_black_alpha(110),
            };
        }
        Theme::Light => {
            let panel = Color32::from_rgb(243, 245, 248);
            v.panel_fill = panel;
            v.window_fill = Color32::WHITE;
            v.extreme_bg_color = Color32::WHITE;
            v.faint_bg_color = Color32::from_rgb(236, 240, 244);
            v.code_bg_color = Color32::from_rgb(236, 240, 244);
            v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(208, 215, 222));
            let w = &mut v.widgets;
            w.noninteractive.bg_fill = panel;
            w.noninteractive.weak_bg_fill = panel;
            w.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(216, 222, 229));
            w.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(36, 41, 47));
            w.inactive.bg_fill = Color32::from_rgb(228, 232, 238);
            w.inactive.weak_bg_fill = Color32::from_rgb(230, 234, 240);
            w.inactive.bg_stroke = Stroke::NONE;
            w.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(36, 41, 47));
            w.hovered.bg_fill = Color32::from_rgb(214, 222, 232);
            w.hovered.weak_bg_fill = Color32::from_rgb(214, 222, 232);
            w.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(180, 192, 207));
            w.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::from_rgb(15, 20, 26));
            w.active.bg_fill = Color32::from_rgb(200, 212, 228);
            w.active.weak_bg_fill = Color32::from_rgb(200, 212, 228);
            w.active.bg_stroke = Stroke::new(1.0_f32, accent);
            w.active.fg_stroke = Stroke::new(1.5_f32, Color32::from_rgb(15, 20, 26));
            w.open.bg_fill = Color32::from_rgb(228, 232, 238);
            w.open.weak_bg_fill = Color32::from_rgb(228, 232, 238);
            v.selection = Selection {
                bg_fill: Color32::from_rgb(191, 219, 254),
                stroke: Stroke::new(1.0_f32, Color32::from_rgb(29, 78, 216)),
            };
            v.hyperlink_color = Color32::from_rgb(29, 100, 216);
            v.window_shadow = Shadow {
                offset: [0, 6],
                blur: 18,
                spread: 0,
                color: Color32::from_black_alpha(35),
            };
            v.popup_shadow = Shadow {
                offset: [0, 3],
                blur: 10,
                spread: 0,
                color: Color32::from_black_alpha(30),
            };
        }
        Theme::Hacker => {
            let green = Color32::from_rgb(110, 240, 140);
            let bright = Color32::from_rgb(190, 255, 205);
            let line = Color32::from_rgb(20, 70, 35);
            let panel = Color32::from_rgb(6, 11, 7);
            v.override_text_color = Some(green);
            v.panel_fill = panel;
            v.window_fill = Color32::from_rgb(8, 14, 9);
            v.extreme_bg_color = Color32::BLACK;
            v.faint_bg_color = Color32::from_rgb(10, 20, 12);
            v.code_bg_color = Color32::from_rgb(10, 20, 12);
            v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0, 150, 60));
            let w = &mut v.widgets;
            w.noninteractive.bg_fill = panel;
            w.noninteractive.weak_bg_fill = panel;
            w.noninteractive.bg_stroke = Stroke::new(1.0_f32, line);
            w.noninteractive.fg_stroke = Stroke::new(1.0_f32, green);
            w.inactive.bg_fill = Color32::from_rgb(12, 26, 15);
            w.inactive.weak_bg_fill = Color32::from_rgb(10, 22, 13);
            w.inactive.bg_stroke = Stroke::new(1.0_f32, line);
            w.inactive.fg_stroke = Stroke::new(1.0_f32, green);
            w.hovered.bg_fill = Color32::from_rgb(16, 44, 22);
            w.hovered.weak_bg_fill = Color32::from_rgb(16, 44, 22);
            w.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
            w.hovered.fg_stroke = Stroke::new(1.5_f32, bright);
            w.active.bg_fill = Color32::from_rgb(20, 64, 30);
            w.active.weak_bg_fill = Color32::from_rgb(20, 64, 30);
            w.active.bg_stroke = Stroke::new(1.0_f32, accent);
            w.active.fg_stroke = Stroke::new(1.5_f32, bright);
            w.open.bg_fill = Color32::from_rgb(12, 26, 15);
            w.open.weak_bg_fill = Color32::from_rgb(12, 26, 15);
            v.selection = Selection {
                bg_fill: Color32::from_rgb(0, 90, 35),
                stroke: Stroke::new(1.0_f32, bright),
            };
            v.hyperlink_color = accent_soft();
            v.window_shadow = Shadow::NONE;
            v.popup_shadow = Shadow::NONE;
        }
    }
    for wv in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        wv.corner_radius = CornerRadius::same(radius);
        wv.expansion = 0.0;
    }
    v.window_corner_radius = CornerRadius::same(if theme == Theme::Hacker { 2 } else { 10 });
    v.menu_corner_radius = CornerRadius::same(if theme == Theme::Hacker { 2 } else { 8 });
    v.indent_has_left_vline = false;
    v.striped = true;

    // the Hacker theme uses monospace everywhere for a terminal feel
    let family = if theme == Theme::Hacker {
        FontFamily::Monospace
    } else {
        FontFamily::Proportional
    };
    let (body, small) = if theme == Theme::Hacker {
        (13.0, 11.0)
    } else {
        (13.5, 11.0)
    };
    // egui keeps one style for dark and one for light, and follows the system unless told
    // otherwise. Pick the matching one, or a light system would show egui's plain light style.
    ctx.set_theme(if theme.is_dark() {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.style_mut(|s| {
        s.visuals = v;
        let sp = &mut s.spacing;
        sp.item_spacing = egui::vec2(8.0, 6.0);
        sp.button_padding = egui::vec2(10.0, 4.0);
        sp.interact_size.y = 24.0;
        sp.indent = 12.0;
        sp.menu_margin = Margin::same(6);
        sp.window_margin = Margin::same(12);
        sp.icon_spacing = 6.0;
        // Scroll bars take their own space. The floating default is drawn over the content
        // and covered right-aligned buttons, such as the + in the entity palette.
        sp.scroll = egui::style::ScrollStyle::solid();
        s.text_styles = [
            (TextStyle::Heading, FontId::new(18.0, family.clone())),
            (TextStyle::Body, FontId::new(body, family.clone())),
            (TextStyle::Button, FontId::new(body, family.clone())),
            (TextStyle::Small, FontId::new(small, family.clone())),
            (
                TextStyle::Monospace,
                FontId::new(12.5, FontFamily::Monospace),
            ),
        ]
        .into();
    });
}

/// A full-width list row: left-aligned text, rounded hover highlight, and a small play
/// arrow on hover. Used for transform and machine lists instead of centred grey buttons.
pub fn run_row(ui: &mut egui::Ui, text: egui::RichText, enabled: bool) -> egui::Response {
    let h = 24.0;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::click());
    let resp = resp.on_hover_cursor(if enabled {
        egui::CursorIcon::PointingHand
    } else {
        egui::CursorIcon::Default
    });
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(5), v.widgets.hovered.weak_bg_fill);
            let c = egui::pos2(rect.right() - 12.0, rect.center().y);
            p.add(egui::Shape::convex_polygon(
                vec![
                    c + egui::vec2(-4.0, -5.0),
                    c + egui::vec2(5.0, 0.0),
                    c + egui::vec2(-4.0, 5.0),
                ],
                if enabled {
                    accent_soft()
                } else {
                    v.weak_text_color()
                },
                Stroke::NONE,
            ));
        }
        let color = if enabled {
            v.text_color()
        } else {
            v.weak_text_color()
        };
        let galley = egui::WidgetText::from(text.color(color)).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            rect.width() - 30.0,
            TextStyle::Body,
        );
        p.galley(
            egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
    }
    resp
}

/// Small section caption, e.g. "ENTITY PALETTE".
pub fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .size(11.0)
            .strong()
            .color(ui.visuals().weak_text_color()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The system's light or dark mode is only known once the first frame starts, after the
    /// theme was applied. It must not replace the theme chosen in mThreads.
    #[test]
    fn chosen_theme_survives_system_mode() {
        for system in [egui::Theme::Light, egui::Theme::Dark] {
            for theme in [Theme::Light, Theme::Dark, Theme::Hacker] {
                let ctx = egui::Context::default();
                apply(&ctx, theme);
                let input = egui::RawInput {
                    system_theme: Some(system),
                    ..Default::default()
                };
                let _ = ctx.run(input, |_| {});
                let style = ctx.style();
                let case = format!("{} on a {system:?} system", theme.name());
                assert_eq!(style.visuals.dark_mode, theme.is_dark(), "{case}");
                assert!(!style.spacing.scroll.floating, "{case}: scroll bars");
            }
        }
    }
}
