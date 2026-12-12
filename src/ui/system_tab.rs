use super::widgets;
use crate::actions::ConfirmKind;
use crate::app::App;
use crate::i18n::t;
use crate::system::{self, MAINT, TOOLS};
use eframe::egui::{self, vec2, RichText, Ui};

fn info_row(ui: &mut Ui, label: &str, value: &str) {
    let p = widgets::pal(ui);
    ui.label(RichText::new(label).color(p.weak));
    ui.label(value);
    ui.end_row();
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let l = app.lang();
    let p = widgets::pal(ui);
    app.load_sys_info();
    let (loading, info) = {
        let s = app.sys.lock().unwrap();
        (s.loading, s.info.clone())
    };
    let busy = app.shared.is_busy();

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        // ---- this PC
        widgets::card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(l, "This PC", "Этот компьютер")).size(18.0).strong());
            ui.add_space(4.0);
            match &info {
                Some(i) => {
                    egui::Grid::new("sysinfo").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                        info_row(ui, t(l, "Windows", "Windows"), &format!("{}  (build {}, {})", i.os, i.build, i.arch));
                        info_row(ui, t(l, "Processor", "Процессор"), &format!("{}  ({} / {})", i.cpu, i.cores, i.threads));
                        info_row(ui, t(l, "Memory", "Память"), &format!("{:.1} {}", i.ram_gb, t(l, "GB", "ГБ")));
                        info_row(ui, t(l, "Graphics", "Видеокарта"), &i.gpu);
                        info_row(ui, t(l, "Motherboard", "Материнская плата"), &i.board);
                        info_row(ui, t(l, "Uptime", "Работает без перезагрузки"), &format!("{} {}", i.uptime_h, t(l, "h", "ч")));
                    });
                }
                None if loading => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(t(l, "Reading system info...", "Читаю данные системы..."));
                    });
                }
                None => {
                    ui.label(t(l, "Could not read system info.", "Не удалось получить данные системы."));
                }
            }
        });

        // ---- WinSetup itself
        widgets::card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(l, "WinSetup resource use", "Нагрузка самой программы")).size(18.0).strong());
            ui.label(format!(
                "CPU: {:.1}%     RAM: {:.0} MB",
                app.perf.cpu_pct, app.perf.mem_mb
            ));
            let fps = if app.frame_ms > 0.0 { format!("{:.0} ms (~{:.0} FPS)", app.frame_ms, 1000.0 / app.frame_ms.max(1.0)) } else { "-".to_string() };
            ui.label(format!(
                "{}: {:.1} ms   |   {}: {}",
                t(l, "Interface code per frame", "Код интерфейса на кадр"),
                app.ui_ms,
                t(l, "time between frames while moving the mouse", "время между кадрами при движении мыши"),
                fps
            ));
            ui.label(RichText::new(t(l,
                "Move the mouse over the window for a few seconds to measure. Updated every 2 seconds. If CPU stays high with nothing running, please tell me.",
                "Поводите мышкой по окну несколько секунд, чтобы замерить. Обновляется каждые 2 секунды. Если CPU высокий без дела, сообщите мне.")).small().color(p.weak));
        });

        // ---- quick tools
        widgets::card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(l, "Windows tools", "Инструменты Windows")).size(18.0).strong());
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for tool in TOOLS {
                    let label = if l.is_ru() { tool.ru } else { tool.en };
                    if ui.add(egui::Button::new(label).min_size(vec2(210.0, 36.0))).clicked() {
                        system::open_tool(tool.target);
                    }
                }
            });
        });

        // ---- maintenance
        widgets::card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(l, "Maintenance and repair", "Обслуживание и ремонт")).size(18.0).strong());
            ui.add_space(4.0);
            for (i, m) in MAINT.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(if l.is_ru() { m.ru } else { m.en }).strong());
                        ui.label(RichText::new(if l.is_ru() { m.desc_ru } else { m.desc_en }).small().color(p.weak));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled(!busy, egui::Button::new(t(l, "Run", "Запустить")).min_size(vec2(110.0, 32.0))).clicked() {
                            app.request(ConfirmKind::Maintenance(i));
                        }
                    });
                });
                ui.separator();
            }
        });
        ui.add_space(20.0);
    });
}
