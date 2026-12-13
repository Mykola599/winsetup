pub mod debloat_tab;
pub mod disks_tab;
pub mod install_tab;
pub mod office_tab;
pub mod presets_tab;
pub mod settings_tab;
pub mod system_tab;
pub mod tweaks_tab;
pub mod widgets;

use crate::actions::ConfirmKind;
use crate::app::{App, Tab};
use crate::i18n::t;
use crate::system::MAINT;
use crate::theme::ACCENT;
use eframe::egui::{self, vec2, Align2, Color32, FontId, Frame, Margin, Rect, RichText, Sense, TextStyle};
use std::sync::atomic::Ordering;

pub fn top_bar(app: &mut App, ctx: &egui::Context) {
    let l = app.lang();
    let p = crate::theme::palette(app.settings.dark);
    egui::TopBottomPanel::top("tabs")
        .frame(Frame::none().fill(p.panel).inner_margin(Margin::symmetric(16.0, 10.0)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                // logo + name: click = back to the main screen
                let galley = ui.painter().layout_no_wrap("WinSetup".into(), FontId::proportional(21.0), ACCENT);
                let (rect, resp) = ui.allocate_exact_size(vec2(36.0 + galley.size().x, 32.0), Sense::click());
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                let logo = Rect::from_min_size(rect.min + vec2(0.0, 1.0), vec2(30.0, 30.0));
                let fill = if resp.hovered() { crate::theme::mix(ACCENT, Color32::WHITE, 0.2) } else { ACCENT };
                ui.painter().rect_filled(logo, 9.0, fill);
                ui.painter().text(logo.center(), Align2::CENTER_CENTER, "W", FontId::proportional(19.0), Color32::WHITE);
                ui.painter().galley(egui::pos2(rect.min.x + 38.0, rect.center().y - galley.size().y / 2.0), galley, ACCENT);
                if resp.clicked() {
                    app.go_home();
                }

                ui.add_space(10.0);
                for (tab, name) in [
                    (Tab::Install, t(l, "Programs", "Программы")),
                    (Tab::Presets, t(l, "Presets", "Наборы")),
                    (Tab::Office, "Office"),
                    (Tab::Tweaks, t(l, "Tweaks", "Твики")),
                    (Tab::Debloat, t(l, "Debloat", "Очистка")),
                    (Tab::Disks, t(l, "Disks", "Диски")),
                    (Tab::System, t(l, "My PC", "Мой ПК")),
                    (Tab::Settings, t(l, "Settings", "Настройки")),
                ] {
                    if widgets::pill(ui, app.tab == tab, name).clicked() {
                        app.tab = tab;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t(l, "Log", "Журнал")).clicked() {
                        app.show_log = !app.show_log;
                    }
                    if app.shared.is_busy() {
                        ui.spinner();
                    }
                });
            });
        });
}

pub fn log_panel(app: &mut App, ctx: &egui::Context) {
    if !app.show_log {
        return;
    }
    let l = app.lang();
    let p = crate::theme::palette(app.settings.dark);
    egui::TopBottomPanel::bottom("log")
        .resizable(true)
        .default_height(160.0)
        .frame(Frame::none().fill(p.panel).inner_margin(Margin::same(12.0)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t(l, "Log", "Журнал")).strong());
                if app.shared.is_busy() {
                    let total = app.shared.dl_total.load(Ordering::Relaxed);
                    let done = app.shared.dl_done.load(Ordering::Relaxed);
                    if total > 0 && done < total {
                        ui.add(
                            egui::ProgressBar::new(done as f32 / total as f32)
                                .desired_width(240.0)
                                .text(format!("{:.1} / {:.1} MB", done as f64 / 1e6, total as f64 / 1e6)),
                        );
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t(l, "Hide", "Скрыть")).clicked() {
                        app.show_log = false;
                    }
                    if ui.button(t(l, "Clear", "Очистить")).clicked() {
                        if let Ok(mut g) = app.shared.log.lock() {
                            g.clear();
                        }
                    }
                });
            });
            // only the visible lines are laid out
            let row_h = ui.text_style_height(&TextStyle::Monospace);
            if let Ok(g) = app.shared.log.lock() {
                let n = g.len();
                egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show_rows(ui, row_h, n, |ui, range| {
                    for i in range {
                        ui.monospace(&g[i]);
                    }
                });
            }
        });
}

/// "Are you sure?" window for installs, tweaks, removals and maintenance.
pub fn confirm_dialog(app: &mut App, ctx: &egui::Context) {
    let Some(kind) = app.confirm else { return };
    let l = app.lang();
    let (title, msg): (&str, String) = match kind {
        ConfirmKind::Install => (
            t(l, "Install programs", "Установка программ"),
            format!("{} {}?", t(l, "Install selected programs:", "Установить выбранные программы:"), app.sel_apps.len()),
        ),
        ConfirmKind::Tweaks { undo: false } => (
            t(l, "Apply tweaks", "Применение твиков"),
            format!("{} {}?", t(l, "Apply selected tweaks:", "Применить выбранные твики:"), app.sel_tweaks.len()),
        ),
        ConfirmKind::Tweaks { undo: true } => (
            t(l, "Undo tweaks", "Откат твиков"),
            format!("{} {}?", t(l, "Undo selected tweaks:", "Откатить выбранные твики:"), app.sel_tweaks.len()),
        ),
        ConfirmKind::Remove => (
            t(l, "Remove Windows apps", "Удаление приложений Windows"),
            format!("{} {}?", t(l, "Remove selected apps for all users:", "Удалить выбранные приложения для всех пользователей:"), app.sel_appx.len()),
        ),
        ConfirmKind::Restore => (
            t(l, "Restore Windows apps", "Возврат приложений Windows"),
            format!("{} {}?", t(l, "Restore selected apps:", "Вернуть выбранные приложения:"), app.sel_appx.len()),
        ),
        ConfirmKind::Office(a) => {
            use crate::office::Action as OA;
            let m = match a {
                OA::Install => t(l, "Download and install Office with the selected options?", "Скачать и установить Office с выбранными параметрами?"),
                OA::Download => t(l, "Download the Office installation files to the selected folder?", "Скачать файлы установки Office в выбранную папку?"),
                OA::Remove => t(l, "Remove ALL Microsoft Office from this PC?", "Удалить ВЕСЬ Microsoft Office с этого ПК?"),
                OA::RepairQuick => t(l, "Run a quick repair of Office?", "Запустить быстрое восстановление Office?"),
                OA::RepairFull => t(l, "Run an online repair of Office? It reinstalls Office files and takes longer.", "Запустить восстановление Office через интернет? Файлы переустанавливаются, это дольше."),
                OA::Update => t(l, "Update Office now?", "Обновить Office сейчас?"),
                OA::Status | OA::Key => "",
            };
            ("Office", m.to_string())
        }
        ConfirmKind::Maintenance(i) => {
            let m = &MAINT[i.min(MAINT.len() - 1)];
            (
                t(l, "Maintenance", "Обслуживание"),
                format!("{}\n{}", if l.is_ru() { m.ru } else { m.en }, if l.is_ru() { m.desc_ru } else { m.desc_en }),
            )
        }
    };
    egui::Window::new(title)
        .id(egui::Id::new("confirm_window"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.label(msg);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::primary_button(ui, t(l, "Yes, go", "Да, выполнить"), true).clicked() {
                    app.confirm = None;
                    app.execute(kind);
                }
                if ui.button(t(l, "Cancel", "Отмена")).clicked() {
                    app.confirm = None;
                }
            });
        });
}
