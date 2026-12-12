use super::widgets;
use crate::app::App;
use crate::data::categories;
use crate::i18n::{cat, t};
use crate::actions::ConfirmKind;
use crate::theme::ORANGE;
use eframe::egui::{self, Frame, Margin, RichText};

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let l = app.lang();

    egui::TopBottomPanel::bottom("debloat_bar")
        .frame(Frame::none().inner_margin(Margin { top: 10.0, ..Default::default() }))
        .show_inside(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let busy = app.shared.is_busy();
                let n = app.sel_appx.len();
                if widgets::danger_button(ui, &format!("{} ({n})", t(l, "Remove selected", "Удалить выбранное")), !busy && n > 0).clicked() {
                    app.request(ConfirmKind::Remove);
                }
                if ui.add_enabled(!busy && n > 0, egui::Button::new(t(l, "Restore selected", "Вернуть выбранное"))).clicked() {
                    app.request(ConfirmKind::Restore);
                }
                if ui.button(t(l, "Select all", "Выбрать всё")).clicked() {
                    app.sel_appx = app.data.appx.iter().map(|a| a.id.clone()).collect();
                }
                if ui.button(t(l, "Clear", "Сбросить")).clicked() {
                    app.sel_appx.clear();
                }
            });
        });

    egui::CentralPanel::default().frame(Frame::none()).show_inside(ui, |ui| {
        widgets::banner(ui, ORANGE, t(l,
            "Removes preinstalled Microsoft apps for all users. Check the list first: Calculator, Photos, Notepad and Store are not here on purpose.",
            "Удаляет предустановленные приложения Microsoft для всех пользователей. Проверьте список: Калькулятор, Фото, Блокнот и Магазин сюда не включены специально."));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for c in categories(app.data.appx.iter().map(|a| a.category.as_str())) {
                ui.add_space(4.0);
                ui.label(RichText::new(cat(l, &c)).size(18.0).strong());
                for i in 0..app.data.appx.len() {
                    if app.data.appx[i].category != c {
                        continue;
                    }
                    let id = app.data.appx[i].id.clone();
                    let mut on = app.sel_appx.contains(&id);
                    widgets::card(ui).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            widgets::toggle(ui, &mut on);
                            ui.label(RichText::new(app.data.appx[i].name(l)).strong());
                        });
                    });
                    if on { app.sel_appx.insert(id); } else { app.sel_appx.remove(&id); }
                }
            }
            ui.add_space(20.0);
        });
    });
}
