use super::widgets;
use crate::actions::ConfirmKind;
use crate::app::App;
use crate::i18n::t;
use crate::office::{self, Action, Family, Mode, APPS, CHANNELS, LANGS, SUITES};
use crate::theme::{ACCENT, ORANGE};
use eframe::egui::{self, vec2, Align2, Color32, FontId, RichText, Sense, Stroke, Ui};

fn section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    widgets::card(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(17.0).strong());
        ui.add_space(4.0);
        body(ui);
    });
}

/// Radio-style row.
fn choice(ui: &mut Ui, selected: bool, label: &str) -> bool {
    let p = widgets::pal(ui);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.hovered() {
        ui.painter().rect_filled(rect, 8.0, p.card_hover);
    }
    let c = rect.left_center() + vec2(16.0, 0.0);
    ui.painter().circle_stroke(c, 8.0, Stroke::new(1.5_f32, if selected { ACCENT } else { p.weak }));
    if selected {
        ui.painter().circle_filled(c, 4.5, ACCENT);
    }
    ui.painter().text(rect.left_center() + vec2(34.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(15.0), p.text);
    resp.clicked()
}

/// Pill that can be switched on and off.
fn chip_toggle(ui: &mut Ui, on: bool, label: &str) -> bool {
    let p = widgets::pal(ui);
    let col = if on { Color32::WHITE } else { p.text };
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(14.0), col);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(22.0, 12.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let fill = if on { ACCENT } else if resp.hovered() { p.card_hover } else { p.card };
    ui.painter().rect_filled(rect, 10.0, fill);
    if !on {
        ui.painter().rect_stroke(rect, 10.0, Stroke::new(1.0_f32, p.border));
    }
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, col);
    resp.clicked()
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let l = app.lang();
    let ru = l.is_ru();
    let p = widgets::pal(ui);
    let busy = app.shared.is_busy();

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(940.0);
        ui.label(RichText::new("Microsoft Office").size(22.0).strong());
        widgets::banner(ui, ACCENT, t(l,
            "Office is downloaded from Microsoft's own servers with the official Office Deployment Tool. A license is not included: sign in with your Microsoft account or enter your own product key. No license? Free options: Office on the web (office.com), LibreOffice and ONLYOFFICE (Programs tab).",
            "Office скачивается с серверов Microsoft официальным Office Deployment Tool. Лицензия не входит: войдите в аккаунт Microsoft или введите свой ключ. Нет лицензии? Бесплатно: Office в браузере (office.com), LibreOffice и ONLYOFFICE (вкладка «Программы»)."));

        // ---- 1. edition
        section(ui, t(l, "1. Edition", "1. Версия"), |ui| {
            let mut last: Option<Family> = None;
            for (i, s) in SUITES.iter().enumerate() {
                if last != Some(s.family) {
                    last = Some(s.family);
                    ui.add_space(4.0);
                    ui.label(RichText::new(s.family.title(ru)).strong().color(p.weak));
                }
                if choice(ui, app.office.suite == i, if ru { s.ru } else { s.en }) {
                    app.office.suite = i;
                }
            }
            let fam = SUITES[app.office.suite.min(SUITES.len() - 1)].family;
            ui.add_space(6.0);
            if fam.project().is_some() {
                ui.horizontal(|ui| {
                    widgets::toggle(ui, &mut app.office.project);
                    ui.label(t(l, "Add Project (professional)", "Добавить Project (профессиональный)"));
                });
            } else {
                app.office.project = false;
            }
            if fam.visio().is_some() {
                ui.horizontal(|ui| {
                    widgets::toggle(ui, &mut app.office.visio);
                    ui.label(t(l, "Add Visio (professional)", "Добавить Visio (профессиональный)"));
                });
            } else {
                app.office.visio = false;
            }
            if fam.is_volume() {
                ui.label(RichText::new(t(l,
                    "Volume (LTSC) editions need a volume license from your organization or school.",
                    "Корпоративные (LTSC) версии требуют корпоративной лицензии от вашей организации или школы.")).small().color(ORANGE));
            }
        });

        // ---- 2. apps
        section(ui, t(l, "2. Apps to install", "2. Какие приложения ставить"), |ui| {
            ui.label(RichText::new(t(l, "Switched-on apps are installed.", "Включённые приложения будут установлены.")).small().color(p.weak));
            ui.horizontal_wrapped(|ui| {
                for a in APPS {
                    let on = !app.office.excluded.contains(a.id);
                    if chip_toggle(ui, on, if ru { a.ru } else { a.en }) {
                        if on {
                            app.office.excluded.insert(a.id.to_string());
                        } else {
                            app.office.excluded.remove(a.id);
                        }
                    }
                }
            });
        });

        // ---- 3. languages
        section(ui, t(l, "3. Languages", "3. Языки"), |ui| {
            ui.label(RichText::new(t(l,
                "The first selected one in the list is the main language. None selected = same as Windows.",
                "Главным становится первый выбранный в списке. Ничего не выбрано = как в Windows.")).small().color(p.weak));
            ui.horizontal_wrapped(|ui| {
                for (code, name) in LANGS {
                    let on = app.office.langs.contains(*code);
                    if chip_toggle(ui, on, name) {
                        if on {
                            app.office.langs.remove(*code);
                        } else {
                            app.office.langs.insert(code.to_string());
                        }
                    }
                }
            });
        });

        // ---- 4. options
        section(ui, t(l, "4. Options", "4. Параметры"), |ui| {
            let fam = SUITES[app.office.suite.min(SUITES.len() - 1)].family;
            ui.label(RichText::new(t(l, "Architecture", "Разрядность")).color(p.weak));
            widgets::segmented(ui, &mut app.office.x64, &[(true, "64-bit".to_string()), (false, "32-bit".to_string())]);
            if fam.channel_fixed().is_none() {
                ui.add_space(4.0);
                ui.label(RichText::new(t(l, "Update channel", "Канал обновлений")).color(p.weak));
                let opts: Vec<(usize, String)> = CHANNELS
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (i, (if ru { c.ru } else { c.en }).to_string()))
                    .collect();
                widgets::segmented(ui, &mut app.office.channel, &opts);
            }
            ui.add_space(4.0);
            ui.label(RichText::new(t(l, "Installer window", "Окно установщика")).color(p.weak));
            widgets::segmented(ui, &mut app.office.silent, &[
                (false, t(l, "Show progress", "Показывать ход установки").to_string()),
                (true, t(l, "Silent", "Без окна").to_string()),
            ]);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                widgets::toggle(ui, &mut app.office.remove_msi);
                ui.label(t(l, "Remove older Office versions (MSI) first", "Сначала удалить старые версии Office (MSI)"));
            });
            ui.add_space(6.0);
            ui.label(RichText::new(t(l,
                "Folder for installation files (optional). Download once, then install offline from it.",
                "Папка для файлов установки (по желанию). Скачайте один раз и ставьте потом без интернета.")).color(p.weak));
            ui.add(
                egui::TextEdit::singleline(&mut app.office.folder)
                    .hint_text(office::default_folder())
                    .desired_width(520.0)
                    .margin(vec2(10.0, 7.0)),
            );
        });

        // ---- 5. run
        section(ui, t(l, "5. Run", "5. Запуск"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if widgets::primary_button(ui, t(l, "Install Office", "Установить Office"), !busy).clicked() {
                    app.request(ConfirmKind::Office(Action::Install));
                }
                if ui.add_enabled(!busy, egui::Button::new(t(l, "Download files only", "Только скачать файлы")).min_size(vec2(170.0, 38.0))).clicked() {
                    app.request(ConfirmKind::Office(Action::Download));
                }
                if widgets::danger_button(ui, t(l, "Remove Office", "Удалить Office"), !busy).clicked() {
                    app.request(ConfirmKind::Office(Action::Remove));
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                widgets::toggle(ui, &mut app.office.show_xml);
                ui.label(t(l, "Show the configuration (XML)", "Показать конфигурацию (XML)"));
            });
            if app.office.show_xml {
                let xml = office::build_config(&app.office, Mode::Install);
                let mut view: &str = &xml;
                ui.add(egui::TextEdit::multiline(&mut view).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY));
            }
        });

        // ---- 6. tools
        section(ui, t(l, "Tools for installed Office", "Инструменты для установленного Office"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!busy, egui::Button::new(t(l, "License status", "Состояние лицензии")).min_size(vec2(170.0, 36.0))).clicked() {
                    app.run_office(Action::Status);
                }
                if ui.add_enabled(!busy, egui::Button::new(t(l, "Quick repair", "Быстрое восстановление")).min_size(vec2(190.0, 36.0))).clicked() {
                    app.request(ConfirmKind::Office(Action::RepairQuick));
                }
                if ui.add_enabled(!busy, egui::Button::new(t(l, "Online repair", "Восстановление через интернет")).min_size(vec2(230.0, 36.0))).clicked() {
                    app.request(ConfirmKind::Office(Action::RepairFull));
                }
                if ui.add_enabled(!busy, egui::Button::new(t(l, "Update now", "Обновить сейчас")).min_size(vec2(150.0, 36.0))).clicked() {
                    app.request(ConfirmKind::Office(Action::Update));
                }
            });
            ui.add_space(8.0);
            ui.label(RichText::new(t(l, "Enter my own product key (activates online with Microsoft)", "Ввести свой ключ продукта (активация онлайн через Microsoft)")).color(p.weak));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.office.key)
                        .hint_text("XXXXX-XXXXX-XXXXX-XXXXX-XXXXX")
                        .desired_width(380.0)
                        .margin(vec2(10.0, 7.0)),
                );
                if ui.add_enabled(!busy && !app.office.key.trim().is_empty(), egui::Button::new(t(l, "Activate", "Активировать")).min_size(vec2(130.0, 36.0))).clicked() {
                    app.run_office(Action::Key);
                }
            });
        });
        ui.add_space(20.0);
    });
}
