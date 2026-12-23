//! Look and feel: colours, spacing, rounding and text sizes for the whole UI.

use eframe::egui::{
    self, epaint::Shadow, style::Selection, Color32, CornerRadius, FontFamily, FontId, Margin,
    Stroke, TextStyle, Visuals,
};

/// Brand accent (matches the logo's blue node).
pub const ACCENT: Color32 = Color32::from_rgb(59, 130, 246);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(96, 165, 250);
pub const OK: Color32 = Color32::from_rgb(74, 196, 128);
pub const WARN: Color32 = Color32::from_rgb(245, 166, 35);
pub const ERR: Color32 = Color32::from_rgb(240, 98, 98);

/// Colours used when painting the graph canvas.
pub struct CanvasColors {
    pub bg: Color32,
    pub grid: Color32,
    pub edge: Color32,
    pub edge_dim: Color32,
    pub label: Color32,
    pub label_bg: Color32,
    pub shadow: Color32,
    pub select: Color32,
}

pub fn canvas(dark: bool) -> CanvasColors {
    if dark {
        CanvasColors {
            bg: Color32::from_rgb(13, 17, 23),
            grid: Color32::from_rgb(33, 40, 51),
            edge: Color32::from_rgba_unmultiplied(139, 152, 173, 120),
            edge_dim: Color32::from_rgba_unmultiplied(139, 152, 173, 28),
            label: Color32::from_rgb(201, 209, 217),
            label_bg: Color32::from_rgba_unmultiplied(13, 17, 23, 200),
            shadow: Color32::from_black_alpha(110),
            select: Color32::WHITE,
        }
    } else {
        CanvasColors {
            bg: Color32::from_rgb(248, 250, 252),
            grid: Color32::from_rgb(222, 227, 234),
            edge: Color32::from_rgba_unmultiplied(90, 104, 125, 125),
            edge_dim: Color32::from_rgba_unmultiplied(90, 104, 125, 30),
            label: Color32::from_rgb(36, 41, 47),
            label_bg: Color32::from_rgba_unmultiplied(248, 250, 252, 215),
            shadow: Color32::from_black_alpha(45),
            select: Color32::from_rgb(29, 78, 216),
        }
    }
}

/// Apply the mThreads theme to the whole app.
pub fn apply(ctx: &egui::Context, dark: bool) {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let r6 = CornerRadius::same(6);
    if dark {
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
        w.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        w.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
        w.open.bg_fill = Color32::from_rgb(36, 43, 54);
        w.open.weak_bg_fill = Color32::from_rgb(36, 43, 54);
        v.selection = Selection {
            bg_fill: Color32::from_rgb(31, 78, 160),
            stroke: Stroke::new(1.0_f32, Color32::from_rgb(191, 219, 254)),
        };
        v.hyperlink_color = ACCENT_SOFT;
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
    } else {
        let panel = Color32::from_rgb(241, 244, 248);
        v.panel_fill = panel;
        v.window_fill = Color32::from_rgb(252, 253, 254);
        v.extreme_bg_color = Color32::WHITE;
        v.faint_bg_color = Color32::from_rgb(234, 238, 243);
        v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(208, 215, 222));
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = panel;
        w.noninteractive.weak_bg_fill = panel;
        w.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(216, 222, 229));
        w.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(36, 41, 47));
        w.inactive.bg_fill = Color32::from_rgb(225, 230, 237);
        w.inactive.weak_bg_fill = Color32::from_rgb(228, 233, 239);
        w.inactive.bg_stroke = Stroke::NONE;
        w.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(36, 41, 47));
        w.hovered.bg_fill = Color32::from_rgb(212, 220, 230);
        w.hovered.weak_bg_fill = Color32::from_rgb(212, 220, 230);
        w.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(180, 192, 207));
        w.active.bg_fill = Color32::from_rgb(198, 210, 226);
        w.active.weak_bg_fill = Color32::from_rgb(198, 210, 226);
        w.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        v.selection = Selection {
            bg_fill: Color32::from_rgb(191, 219, 254),
            stroke: Stroke::new(1.0_f32, Color32::from_rgb(29, 78, 216)),
        };
        v.hyperlink_color = Color32::from_rgb(29, 100, 216);
        v.window_shadow = Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(40),
        };
        v.popup_shadow = Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(35),
        };
    }
    for wv in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        wv.corner_radius = r6;
        wv.expansion = 0.0;
    }
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.indent_has_left_vline = false;
    v.striped = true;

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
        s.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(18.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(13.5, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(11.0, FontFamily::Proportional),
            ),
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
                    ACCENT_SOFT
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
