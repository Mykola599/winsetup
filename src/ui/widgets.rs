//! Reusable styled widgets.
use crate::theme::{self, Palette, ACCENT};
use eframe::egui::{
    self, text::LayoutJob, vec2, Align2, Color32, FontId, Frame, Margin, Rect, Response, RichText,
    Sense, Stroke, Ui,
};
use std::path::PathBuf;

pub const CARD_H: f32 = 72.0;

pub fn pal(ui: &Ui) -> Palette {
    theme::palette(ui.visuals().dark_mode)
}

/// Rounded card container.
pub fn card(ui: &Ui) -> Frame {
    let p = pal(ui);
    Frame::none()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(12.0)
        .inner_margin(Margin::same(14.0))
}

pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let off = if ui.visuals().dark_mode { Color32::from_rgb(70, 75, 90) } else { Color32::from_rgb(190, 196, 210) };
    ui.painter().rect_filled(rect, 11.0, theme::mix(off, ACCENT, t));
    let cx = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    ui.painter().circle_filled(egui::pos2(cx, rect.center().y), 8.5, Color32::WHITE);
    resp
}

/// Row of mutually exclusive options.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, cur: &mut T, opts: &[(T, String)]) -> bool {
    let p = pal(ui);
    let mut changed = false;
    Frame::none()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, p.border))
        .rounding(10.0)
        .inner_margin(Margin::same(3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (v, label) in opts {
                    let sel = *cur == *v;
                    let col = if sel { Color32::WHITE } else { p.text };
                    let galley = ui.painter().layout_no_wrap(label.clone(), FontId::proportional(15.0), col);
                    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(26.0, 12.0), Sense::click());
                    if sel {
                        ui.painter().rect_filled(rect, 8.0, ACCENT);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(rect, 8.0, p.card_hover);
                    }
                    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, col);
                    if resp.clicked() && !sel {
                        *cur = *v;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Top tab.
pub fn pill(ui: &mut Ui, selected: bool, label: &str) -> Response {
    let p = pal(ui);
    let col = if selected { Color32::WHITE } else { p.text };
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(16.0), col);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(28.0, 14.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 18.0, ACCENT);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 18.0, p.card_hover);
    }
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, col);
    resp
}

/// Sidebar entry with a counter.
pub fn side_item(ui: &mut Ui, label: &str, count: usize, selected: bool) -> Response {
    let p = pal(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 10.0, theme::mix(p.card, ACCENT, 0.25));
        ui.painter().rect_filled(Rect::from_min_size(rect.min + vec2(0.0, 8.0), vec2(3.0, 20.0)), 2.0, ACCENT);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 10.0, p.card_hover);
    }
    ui.painter().text(rect.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(15.0), p.text);
    ui.painter().text(rect.right_center() - vec2(12.0, 0.0), Align2::RIGHT_CENTER, count.to_string(), FontId::proportional(13.0), p.weak);
    resp
}

pub fn primary_button(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(ACCENT)
            .min_size(vec2(150.0, 38.0)),
    )
}

pub fn danger_button(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(theme::RED)
            .min_size(vec2(150.0, 38.0)),
    )
}

pub fn search_box(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    ui.add(
        egui::TextEdit::singleline(text)
            .hint_text(hint)
            .desired_width(width)
            .margin(vec2(12.0, 9.0)),
    )
}

pub fn app_icon(ui: &mut Ui, rect: Rect, path: Option<&PathBuf>, name: &str) {
    if let Some(p) = path {
        let uri = format!("file://{}", p.to_string_lossy().replace('\\', "/"));
        egui::Image::new(uri)
            .fit_to_exact_size(rect.size())
            .rounding(8.0)
            .show_loading_spinner(false)
            .paint_at(ui, rect);
    } else {
        ui.painter().rect_filled(rect, 8.0, theme::avatar_color(name));
        let letter = name.chars().next().unwrap_or('?').to_uppercase().to_string();
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, letter, FontId::proportional(20.0), Color32::WHITE);
    }
}

fn one_line(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32, rows: usize) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple(text.to_string(), font, color, width);
    job.wrap.max_rows = rows;
    job.wrap.break_anywhere = true;
    ui.painter().layout_job(job)
}

/// Clickable program card (whole card toggles selection).
pub fn app_card(ui: &mut Ui, w: f32, selected: bool, icon: Option<&PathBuf>, name: &str, desc: &str) -> Response {
    let p = pal(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, CARD_H), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let fill = if resp.hovered() { p.card_hover } else { p.card };
    ui.painter().rect_filled(rect, 12.0, fill);
    let stroke = if selected { Stroke::new(2.0_f32, ACCENT) } else { Stroke::new(1.0_f32, p.border) };
    ui.painter().rect_stroke(rect, 12.0, stroke);

    app_icon(ui, Rect::from_min_size(rect.min + vec2(12.0, 18.0), vec2(36.0, 36.0)), icon, name);

    let tx = rect.min.x + 60.0;
    let tw = (w - 60.0 - 34.0).max(20.0);
    let ng = one_line(ui, name, FontId::proportional(15.5), p.text, tw, 1);
    if desc.is_empty() {
        ui.painter().galley(egui::pos2(tx, rect.center().y - ng.size().y / 2.0), ng, p.text);
    } else {
        ui.painter().galley(egui::pos2(tx, rect.min.y + 14.0), ng, p.text);
        let dg = one_line(ui, desc, FontId::proportional(12.5), p.weak, tw + 20.0, 2);
        ui.painter().galley(egui::pos2(tx, rect.min.y + 36.0), dg, p.weak);
    }
    if selected {
        let c = egui::pos2(rect.right() - 18.0, rect.top() + 18.0);
        ui.painter().circle_filled(c, 9.0, ACCENT);
        let st = Stroke::new(2.0_f32, Color32::WHITE);
        ui.painter().line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.5)], st);
        ui.painter().line_segment([c + vec2(-1.0, 3.5), c + vec2(4.5, -3.5)], st);
    }
    resp
}

pub fn matches(search: &str, parts: &[&str]) -> bool {
    let s = search.trim().to_lowercase();
    s.is_empty() || parts.iter().any(|p| p.to_lowercase().contains(&s))
}

pub fn banner(ui: &mut Ui, color: Color32, text: &str) {
    Frame::none()
        .fill(theme::mix(pal(ui).bg, color, 0.18))
        .stroke(Stroke::new(1.0_f32, color))
        .rounding(10.0)
        .inner_margin(Margin::symmetric(14.0, 10.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).color(pal(ui).text));
        });
}

/// Small rounded label (used for app names inside presets).
pub fn chip(ui: &mut Ui, text: &str) {
    let p = pal(ui);
    Frame::none()
        .fill(theme::mix(p.card, ACCENT, 0.16))
        .rounding(8.0)
        .inner_margin(Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().color(p.text));
        });
}
