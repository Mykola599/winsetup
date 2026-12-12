use super::widgets;
use crate::actions::ConfirmKind;
use crate::app::{App, Tab};
use crate::data::Preset;
use crate::i18n::t;
use eframe::egui::{self, Color32, Frame, Margin, RichText, Stroke};

const GAP: f32 = 12.0;
const MAX_CHIPS: usize = 12;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let l = app.lang();
    let p = widgets::pal(ui);
    let presets: Vec<Preset> = app.data.presets.clone();

    ui.label(RichText::new(t(l, "Presets", "Наборы")).size(22.0).strong());
    ui.label(RichText::new(t(l,
        "Ready-made bundles for a typical PC. Pick one: programs and tweaks get selected, you can still change anything.",
        "Готовые наборы для типичного ПК. Выберите один: программы и твики отметятся, дальше можно всё поправить.")).color(p.weak));
    ui.add_space(6.0);

    let mut picked: Option<(usize, bool)> = None; // (preset index, install right away)

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let avail = ui.available_width();
        let cols = if avail > 980.0 { 2 } else { 1 };
        let w = (avail - GAP * (cols as f32 - 1.0)) / cols as f32;

        for (row_i, row) in presets.chunks(cols).enumerate() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for (col_i, pr) in row.iter().enumerate() {
                    let idx = row_i * cols + col_i;
                    let color = Color32::from_rgb(pr.color[0], pr.color[1], pr.color[2]);
                    Frame::none()
                        .fill(p.card)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .rounding(14.0)
                        .inner_margin(Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                            ui.set_width(w - 34.0);
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                                ui.painter().rect_filled(r, 12.0, color);
                                let letter = pr.name(l).chars().next().unwrap_or('?').to_uppercase().to_string();
                                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, letter, egui::FontId::proportional(24.0), Color32::WHITE);
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(pr.name(l)).size(18.0).strong());
                                    ui.label(RichText::new(pr.desc(l)).small().color(p.weak));
                                });
                            });
                            ui.add_space(4.0);

                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                let names: Vec<&str> = pr.apps.iter()
                                    .filter_map(|id| app.data.apps.iter().find(|a| &a.id == id).map(|a| a.name.as_str()))
                                    .collect();
                                for n in names.iter().take(MAX_CHIPS) {
                                    widgets::chip(ui, n);
                                }
                                if names.len() > MAX_CHIPS {
                                    widgets::chip(ui, &format!("+{}", names.len() - MAX_CHIPS));
                                }
                            });
                            if !pr.tweaks.is_empty() {
                                ui.label(RichText::new(format!("{}: {}", t(l, "Tweaks included", "Твиков в наборе"), pr.tweaks.len())).small().color(p.weak));
                            }
                            ui.add_space(4.0);

                            ui.horizontal(|ui| {
                                if pr.apps.is_empty() {
                                    if widgets::primary_button(ui, t(l, "Select tweaks", "Выбрать твики"), true).clicked() {
                                        picked = Some((idx, false));
                                    }
                                } else {
                                    if widgets::primary_button(ui, t(l, "Select", "Выбрать"), true).clicked() {
                                        picked = Some((idx, false));
                                    }
                                    if ui.add_enabled(!app.shared.is_busy(), egui::Button::new(t(l, "Install now", "Установить сразу")).min_size(egui::vec2(140.0, 38.0))).clicked() {
                                        picked = Some((idx, true));
                                    }
                                }
                            });
                            });
                        });
                }
            });
            ui.add_space(2.0);
        }
        ui.add_space(20.0);
    });

    if let Some((i, install_now)) = picked {
        let pr = &presets[i];
        for id in &pr.apps {
            if app.data.apps.iter().any(|a| &a.id == id) {
                app.sel_apps.insert(id.clone());
            }
        }
        for id in &pr.tweaks {
            if app.data.tweaks.iter().any(|x| &x.id == id) {
                app.sel_tweaks.insert(id.clone());
            }
        }
        app.category = "All".into();
        app.search.clear();
        if pr.apps.is_empty() {
            app.tab = Tab::Tweaks;
        } else if install_now {
            app.tab = Tab::Install;
            app.request(ConfirmKind::Install);
        } else {
            app.tab = Tab::Install;
        }
    }
}
