use super::widgets;
use crate::app::App;
use crate::data::categories;
use crate::i18n::{cat, t};
use crate::theme::ORANGE;
use crate::actions::ConfirmKind;
use eframe::egui::{self, Frame, Margin, RichText};

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let l = app.lang();
    let p = widgets::pal(ui);
    let cats = categories(app.data.tweaks.iter().map(|t| t.category.as_str()));

    egui::SidePanel::left("tweak_cats").exact_width(190.0).resizable(false).frame(Frame::none()).show_inside(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            if widgets::side_item(ui, &cat(l, "All"), app.data.tweaks.len(), app.category == "All").clicked() {
                app.category = "All".into();
            }
            for c in &cats {
                let n = app.data.tweaks.iter().filter(|x| &x.category == c).count();
                if widgets::side_item(ui, &cat(l, c), n, &app.category == c).clicked() {
                    app.category = c.clone();
                }
            }
        });
    });

    egui::TopBottomPanel::bottom("tweak_bar")
        .frame(Frame::none().inner_margin(Margin { left: 16.0, top: 10.0, ..Default::default() }))
        .show_inside(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let busy = app.shared.is_busy();
                let n = app.sel_tweaks.len();
                if widgets::primary_button(ui, &format!("{} ({n})", t(l, "Apply", "Применить")), !busy && n > 0).clicked() {
                    app.request(ConfirmKind::Tweaks { undo: false });
                }
                if ui.add_enabled(!busy && n > 0, egui::Button::new(t(l, "Undo selected", "Откатить выбранное"))).clicked() {
                    app.request(ConfirmKind::Tweaks { undo: true });
                }
                if ui.button(t(l, "Recommended", "Рекомендуемые")).clicked() {
                    for x in app.data.tweaks.iter().filter(|x| !x.advanced) {
                        app.sel_tweaks.insert(x.id.clone());
                    }
                }
                if ui.button(t(l, "Clear", "Сбросить")).clicked() {
                    app.sel_tweaks.clear();
                }
                ui.add_space(8.0);
                widgets::toggle(ui, &mut app.settings.restore_point);
                ui.label(t(l, "Create restore point first", "Сначала создать точку восстановления"));
            });
        });

    egui::CentralPanel::default()
        .frame(Frame::none().inner_margin(Margin { left: 16.0, ..Default::default() }))
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::search_box(ui, &mut app.search, t(l, "Search tweaks...", "Поиск твиков..."), 360.0);
            });
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let filter = app.search.clone();
                let cat_sel = app.category.clone();
                for c in categories(app.data.tweaks.iter().map(|x| x.category.as_str())) {
                    if cat_sel != "All" && cat_sel != c {
                        continue;
                    }
                    let items: Vec<usize> = app.data.tweaks.iter().enumerate()
                        .filter(|(_, x)| x.category == c && widgets::matches(&filter, &[x.name.as_str(), x.name_ru.as_str(), x.desc.as_str(), x.desc_ru.as_str()]))
                        .map(|(i, _)| i).collect();
                    if items.is_empty() {
                        continue;
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new(cat(l, &c)).size(18.0).strong());
                    for i in items {
                        let tw = &app.data.tweaks[i];
                        let mut on = app.sel_tweaks.contains(&tw.id);
                        widgets::card(ui).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                widgets::toggle(ui, &mut on);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(tw.name(l)).strong());
                                        if tw.advanced {
                                            ui.label(RichText::new(t(l, "advanced", "для опытных")).small().color(ORANGE));
                                        }
                                    });
                                    let d = tw.desc(l);
                                    if !d.is_empty() {
                                        ui.label(RichText::new(d).small().color(p.weak));
                                    }
                                });
                            });
                        });
                        if on { app.sel_tweaks.insert(tw.id.clone()); } else { app.sel_tweaks.remove(&tw.id); }
                    }
                }
                ui.add_space(20.0);
            });
        });
}
