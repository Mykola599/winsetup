//! Look and feel: palette, global style.
use eframe::egui::{self, Color32, FontFamily, FontId, Rounding, Stroke, TextStyle, Visuals};

pub const ACCENT: Color32 = Color32::from_rgb(76, 139, 245);
pub const ORANGE: Color32 = Color32::from_rgb(240, 165, 50);
pub const RED: Color32 = Color32::from_rgb(230, 80, 80);

pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub weak: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: Color32::from_rgb(18, 19, 24),
            panel: Color32::from_rgb(24, 26, 33),
            card: Color32::from_rgb(31, 34, 43),
            card_hover: Color32::from_rgb(40, 44, 56),
            border: Color32::from_rgb(52, 56, 70),
            text: Color32::from_rgb(232, 234, 240),
            weak: Color32::from_rgb(140, 146, 162),
        }
    } else {
        Palette {
            bg: Color32::from_rgb(243, 245, 249),
            panel: Color32::from_rgb(255, 255, 255),
            card: Color32::from_rgb(255, 255, 255),
            card_hover: Color32::from_rgb(236, 241, 252),
            border: Color32::from_rgb(214, 219, 230),
            text: Color32::from_rgb(28, 31, 40),
            weak: Color32::from_rgb(110, 118, 135),
        }
    }
}

pub fn apply(ctx: &egui::Context, dark: bool, zoom: f32) {
    let p = palette(dark);
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.card;
    v.faint_bg_color = p.card;
    v.override_text_color = Some(p.text);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = ACCENT;
    let r = Rounding::same(8.0);
    v.widgets.noninteractive.rounding = r;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.inactive.rounding = r;
    v.widgets.inactive.bg_fill = p.card;
    v.widgets.inactive.weak_bg_fill = p.card;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.hovered.rounding = r;
    v.widgets.hovered.bg_fill = p.card_hover;
    v.widgets.hovered.weak_bg_fill = p.card_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.active.rounding = r;
    v.widgets.open.rounding = r;
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.interaction.selectable_labels = false; // text must not get selected by clicks
        s.spacing.item_spacing = egui::vec2(10.0, 10.0);
        s.spacing.button_padding = egui::vec2(14.0, 7.0);
        s.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(15.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(12.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
    });
    ctx.set_zoom_factor(zoom);
}

/// Stable color for the letter avatar when an app has no icon yet.
pub fn avatar_color(name: &str) -> Color32 {
    let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let palette = [
        (231, 76, 60), (230, 126, 34), (39, 174, 96), (41, 128, 185),
        (142, 68, 173), (22, 160, 133), (192, 57, 43), (52, 73, 94),
    ];
    let (r, g, b) = palette[(h as usize) % palette.len()];
    Color32::from_rgb(r, g, b)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}
