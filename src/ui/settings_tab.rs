use super::widgets;
use crate::app::{App, Tab};
use crate::i18n::{t, Lang};
use crate::icons;
use crate::settings::{app_data_dir, CardSize, Settings};
use crate::sys;
use crate::theme::{self, ACCENT};
use eframe::egui::{self, vec2, Align2, FontId, Rect, RichText, Sense, Stroke, Ui};

fn section(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    widgets::card(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(17.0).strong());
        ui.add_space(4.0);
        body(ui);
    });
}

fn theme_card(ui: &mut Ui, dark: bool, selected: bool, label: &str) -> bool {
    let pal = theme::palette(dark);
    let (rect, resp) = ui.allocate_exact_size(vec2(150.0, 96.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.painter().rect_filled(rect, 12.0, pal.bg);
    ui.painter().rect_stroke(rect, 12.0, if selected { Stroke::new(2.5_f32, ACCENT) } else { Stroke::new(1.0_f32, pal.border) });
    ui.painter().rect_filled(Rect::from_min_size(rect.min + vec2(12.0, 12.0), vec2(126.0, 30.0)), 7.0, pal.card);
    ui.painter().rect_filled(Rect::from_min_size(rect.min + vec2(12.0, 50.0), vec2(60.0, 14.0)), 7.0, ACCENT);
    ui.painter().text(rect.left_bottom() + vec2(14.0, -8.0), Align2::LEFT_BOTTOM, label, FontId::proportional(14.0), pal.text);
    resp.clicked()
}

fn switch(ui: &mut Ui, value: &mut bool, label: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        changed = widgets::toggle(ui, value).changed();
        ui.label(label);
    });
    changed
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let l = app.lang();
    let p = widgets::pal(ui);
    let mut changed = false;

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(780.0);

        section(ui, t(l, "Language", "Язык"), |ui| {
            let opts = [(Lang::En, "English".to_string()), (Lang::Ru, "Русский".to_string())];
            changed |= widgets::segmented(ui, &mut app.settings.lang, &opts);
        });

        section(ui, t(l, "Theme", "Тема"), |ui| {
            ui.horizontal(|ui| {
                if theme_card(ui, true, app.settings.dark, t(l, "Dark", "Тёмная")) {
                    app.settings.dark = true;
                    changed = true;
                }
                if theme_card(ui, false, !app.settings.dark, t(l, "Light", "Светлая")) {
                    app.settings.dark = false;
                    changed = true;
                }
            });
        });

        section(ui, t(l, "Interface", "Интерфейс"), |ui| {
            ui.label(RichText::new(t(l, "Size", "Размер")).color(p.weak));
            ui.horizontal(|ui| {
                if ui.add_enabled(app.settings.scale_pct > 80, egui::Button::new("  -  ")).clicked() {
                    app.settings.scale_pct -= 10;
                    changed = true;
                }
                ui.label(RichText::new(format!("{}%", app.settings.scale_pct)).size(18.0).strong());
                if ui.add_enabled(app.settings.scale_pct < 160, egui::Button::new("  +  ")).clicked() {
                    app.settings.scale_pct += 10;
                    changed = true;
                }
                if ui.button(t(l, "Reset", "Сбросить")).clicked() {
                    app.settings.scale_pct = 100;
                    changed = true;
                }
            });
            ui.add_space(6.0);
            ui.label(RichText::new(t(l, "Program card size", "Размер карточек программ")).color(p.weak));
            let sizes = [
                (CardSize::Compact, t(l, "Small", "Мелкие").to_string()),
                (CardSize::Normal, t(l, "Medium", "Средние").to_string()),
                (CardSize::Large, t(l, "Large", "Крупные").to_string()),
            ];
            changed |= widgets::segmented(ui, &mut app.settings.card_size, &sizes);
            ui.add_space(6.0);
            ui.label(RichText::new(t(l, "Open this tab on start", "Открывать при запуске")).color(p.weak));
            let tabs = [
                (Tab::Install, t(l, "Programs", "Программы").to_string()),
                (Tab::Presets, t(l, "Presets", "Наборы").to_string()),
                (Tab::Tweaks, t(l, "Tweaks", "Твики").to_string()),
                (Tab::System, t(l, "My PC", "Мой ПК").to_string()),
            ];
            changed |= widgets::segmented(ui, &mut app.settings.start_tab, &tabs);
            ui.add_space(6.0);
            changed |= switch(ui, &mut app.settings.show_descriptions, t(l, "Show descriptions on program cards", "Показывать описания на карточках"));
            changed |= switch(ui, &mut app.settings.sort_alpha, t(l, "Sort programs A-Z inside categories", "Сортировать программы по алфавиту в категориях"));
        });

        section(ui, t(l, "Graphics (restart the program to apply)", "Графика (применится после перезапуска)"), |ui| {
            changed |= switch(ui, &mut app.settings.vsync, t(l, "VSync (turn OFF if the mouse feels laggy)", "Вертикальная синхронизация (ВЫКЛЮЧИТЕ, если мышь тормозит)"));
            if cfg!(feature = "wgpu") {
                changed |= switch(ui, &mut app.settings.use_wgpu, t(l, "Use the wgpu renderer (DirectX 12 / Vulkan)", "Использовать рендер wgpu (DirectX 12 / Vulkan)"));
            } else {
                ui.label(RichText::new(t(l,
                    "Alternative renderer: build with `cargo build --release --features wgpu`.",
                    "Другой рендер: соберите программу командой `cargo build --release --features wgpu`.")).small().color(p.weak));
            }
        });

        section(ui, t(l, "Downloads and safety", "Загрузка и безопасность"), |ui| {
            ui.label(RichText::new(t(l, "Parallel connections per file", "Параллельных соединений на файл")).color(p.weak));
            let opts: Vec<(usize, String)> = [1usize, 4, 8, 12, 16].iter().map(|n| (*n, n.to_string())).collect();
            changed |= widgets::segmented(ui, &mut app.settings.download_threads, &opts);
            ui.add_space(6.0);
            changed |= switch(ui, &mut app.settings.confirm_actions, t(l, "Ask before installing, applying or removing", "Спрашивать перед установкой, применением и удалением"));
            changed |= switch(ui, &mut app.settings.verify_signatures, t(l, "Run downloaded installers only if digitally signed", "Запускать скачанные установщики только с цифровой подписью"));
            changed |= switch(ui, &mut app.settings.restore_point, t(l, "Create a restore point before tweaks", "Создавать точку восстановления перед твиками"));
            changed |= switch(ui, &mut app.settings.download_icons, t(l, "Download program icons (Google favicon service)", "Загружать значки программ (сервис favicon Google)"));
        });

        section(ui, t(l, "Data", "Данные"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(t(l, "Open settings folder", "Открыть папку настроек")).clicked() {
                    let _ = std::fs::create_dir_all(app_data_dir());
                    let _ = sys::hidden("explorer").arg(app_data_dir()).spawn();
                }
                if ui.button(t(l, "Reload icons", "Перезагрузить значки")).clicked() {
                    let _ = std::fs::remove_dir_all(icons::cache_dir());
                    app.icons.clear();
                    if app.settings.download_icons {
                        icons::spawn_download(&app.data.apps, app.icons_pending.clone());
                    }
                }
                if ui.button(t(l, "Reset all settings", "Сбросить все настройки")).clicked() {
                    app.settings = Settings::default();
                    changed = true;
                }
            });
            ui.label(RichText::new(t(l,
                "Program, tweak and preset lists are JSON files. Put your own copies in a `data` folder next to the exe to override them.",
                "Списки программ, твиков и наборов — это JSON-файлы. Положите свои копии в папку `data` рядом с exe, и они заменят встроенные.")).small().color(p.weak));
        });

        section(ui, t(l, "Where programs come from", "Откуда берутся программы"), |ui| {
            ui.label(t(l,
                "1) Your flash drive: the `apps` folder next to the exe.\n2) The publisher's official download link from data/apps.json. A downloaded installer is run only if it has a valid digital signature.\n3) winget, Microsoft's package manager. It checks the package hash itself.",
                "1) Ваша флешка: папка `apps` рядом с exe.\n2) Официальная ссылка издателя из data/apps.json. Скачанный установщик запускается, только если у него действительная цифровая подпись.\n3) winget — менеджер пакетов Microsoft. Он сам проверяет хеш пакета."));
        });
        ui.add_space(20.0);
    });

    if changed {
        app.settings.save();
    }
}
