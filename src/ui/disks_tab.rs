use super::widgets;
use crate::app::{App, DiskSel};
use crate::disks::{self, Disk, Part};
use crate::i18n::{t, Lang};
use crate::theme::{self, Palette, ACCENT, ORANGE};
use eframe::egui::{self, vec2, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, Ui};

fn system_letter() -> char {
    std::env::var("SystemDrive").ok().and_then(|s| s.chars().next()).unwrap_or('C').to_ascii_uppercase()
}

fn letter_from(s: &str) -> Option<char> {
    let s = s.trim();
    let c = s.chars().next()?.to_ascii_uppercase();
    (s.chars().count() == 1 && c.is_ascii_alphabetic()).then_some(c)
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let l = app.lang();
    let busy = app.shared.is_busy();

    if !app.disks.requested {
        app.refresh_disks();
    }
    let loading = app.disks.loading.load(std::sync::atomic::Ordering::Relaxed);

    ui.horizontal(|ui| {
        if ui.add_enabled(!busy && !loading, egui::Button::new(t(l, "Refresh", "Обновить"))).clicked() {
            app.refresh_disks();
        }
        if loading {
            ui.spinner();
            ui.label(t(l, "Reading disks...", "Читаю диски..."));
        }
        ui.label(RichText::new(t(l, "Click a section on the map to manage it", "Нажмите на раздел на схеме, чтобы управлять им")).color(widgets::pal(ui).weak));
    });
    widgets::banner(ui, ORANGE, t(l,
        "Disk operations can destroy data. Back up important files first.",
        "Операции с дисками могут уничтожить данные. Сначала сделайте резервную копию важных файлов."));

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let p = widgets::pal(ui);
        let disks_list = app.disks.disks.clone();
        for d in &disks_list {
            draw_disk(app, ui, d, &p, l);
        }
        if disks_list.is_empty() {
            ui.label(t(l, "No disks found (run as administrator).", "Диски не найдены (запустите от имени администратора)."));
        }
        ui.add_space(8.0);
        details(app, ui, l);
        ui.add_space(20.0);
    });
}

fn part_color(pt: &Part) -> Color32 {
    match pt.letter {
        Some(c) if c == system_letter() => ACCENT,
        Some(c) => theme::avatar_color(&c.to_string()),
        None => Color32::from_rgb(96, 102, 120),
    }
}

fn kind_name(l: Lang, pt: &Part) -> String {
    if let Some(c) = pt.letter {
        return if pt.label.is_empty() { format!("{c}:") } else { format!("{c}: {}", pt.label) };
    }
    match pt.kind.as_str() {
        "System" => t(l, "EFI system", "Загрузочный (EFI)").to_string(),
        "Reserved" => t(l, "Reserved", "Зарезервировано").to_string(),
        "Recovery" => t(l, "Recovery", "Восстановление").to_string(),
        _ => t(l, "Volume", "Раздел").to_string(),
    }
}

fn draw_disk(app: &mut App, ui: &mut Ui, d: &Disk, p: &Palette, l: Lang) {
    let parts: Vec<Part> = app.disks.parts.iter().filter(|x| x.disk == d.number).cloned().collect();
    let used: f64 = parts.iter().map(|x| x.size_gb).sum();
    let total = d.size_gb.max(used).max(1.0);
    let free = total - used;

    ui.add_space(6.0);
    ui.label(RichText::new(format!(
        "{} {} - {}   {:.0} {}   {}",
        t(l, "Disk", "Диск"), d.number, d.friendly_name, d.size_gb, t(l, "GB", "ГБ"), d.style
    )).strong().size(16.0));

    // segments: (partition index or None for unallocated, size)
    let mut segs: Vec<(Option<usize>, f64)> = parts.iter().enumerate().map(|(i, x)| (Some(i), x.size_gb)).collect();
    if free > 1.0 {
        segs.push((None, free));
    }

    let avail = ui.available_width();
    let gap = 4.0;
    let usable = avail - gap * (segs.len().saturating_sub(1)) as f32;
    let mut widths: Vec<f32> = segs.iter().map(|(_, s)| ((*s / total) as f32 * usable).max(40.0)).collect();
    let sum: f32 = widths.iter().sum();
    if sum > usable {
        let k = usable / sum;
        widths.iter_mut().for_each(|w| *w *= k);
    }

    let (bar, _) = ui.allocate_exact_size(vec2(avail, 70.0), Sense::hover());
    let mut x = bar.min.x;
    for (i, (pi, size)) in segs.iter().enumerate() {
        let rect = Rect::from_min_size(egui::pos2(x, bar.min.y), vec2(widths[i], bar.height()));
        x += widths[i] + gap;
        let id = ui.id().with(("seg", d.number, i));
        let resp = ui.interact(rect, id, Sense::click());
        let painter = ui.painter().with_clip_rect(rect);

        let selected;
        match pi {
            Some(idx) => {
                let pt = &parts[*idx];
                selected = app.disks.sel == Some(DiskSel::Part(pt.disk, pt.number));
                let col = part_color(pt);
                painter.rect_filled(rect, 10.0, theme::mix(p.card, col, if resp.hovered() { 0.95 } else { 0.82 }));
                if pt.letter.is_some() && pt.size_gb > 0.0 {
                    let frac = ((pt.size_gb - pt.free_gb) / pt.size_gb).clamp(0.0, 1.0) as f32;
                    let track = Rect::from_min_size(rect.left_bottom() + vec2(8.0, -12.0), vec2(rect.width() - 16.0, 5.0));
                    painter.rect_filled(track, 3.0, Color32::from_black_alpha(90));
                    painter.rect_filled(Rect::from_min_size(track.min, vec2(track.width() * frac, 5.0)), 3.0, Color32::WHITE);
                }
                if resp.clicked() {
                    app.disks.sel = Some(DiskSel::Part(pt.disk, pt.number));
                    app.disks.confirm_delete = false;
                }
                if rect.width() > 46.0 {
                    painter.text(rect.min + vec2(10.0, 12.0), Align2::LEFT_TOP, kind_name(l, pt), FontId::proportional(14.0), Color32::WHITE);
                    if rect.width() > 90.0 {
                        let sz = if pt.letter.is_some() {
                            format!("{:.0} / {:.0} {}", pt.size_gb - pt.free_gb, pt.size_gb, t(l, "GB", "ГБ"))
                        } else {
                            format!("{:.1} {}", pt.size_gb, t(l, "GB", "ГБ"))
                        };
                        painter.text(rect.min + vec2(10.0, 32.0), Align2::LEFT_TOP, sz, FontId::proportional(12.5), Color32::from_white_alpha(220));
                    }
                }
            }
            None => {
                selected = app.disks.sel == Some(DiskSel::Free(d.number));
                painter.rect_filled(rect, 10.0, if resp.hovered() { p.card_hover } else { p.card });
                painter.rect_stroke(rect, 10.0, Stroke::new(1.0_f32, p.weak));
                if resp.clicked() {
                    app.disks.sel = Some(DiskSel::Free(d.number));
                    app.disks.new_gb = 0.0;
                }
                painter.text(rect.min + vec2(10.0, 12.0), Align2::LEFT_TOP, t(l, "Unallocated", "Не распределено"), FontId::proportional(14.0), p.text);
                painter.text(rect.min + vec2(10.0, 32.0), Align2::LEFT_TOP, format!("{:.0} {}", size, t(l, "GB", "ГБ")), FontId::proportional(12.5), p.weak);
            }
        }
        if selected {
            ui.painter().rect_stroke(rect.expand(2.0), 11.0, Stroke::new(2.5_f32, Color32::WHITE));
        }
    }
}

fn details(app: &mut App, ui: &mut Ui, l: Lang) {
    let p = widgets::pal(ui);
    let busy = app.shared.is_busy();

    let Some(sel) = app.disks.sel else {
        widgets::card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(l, "Select a section above", "Выберите раздел выше")).color(p.weak));
        });
        return;
    };

    match sel {
        DiskSel::Part(d, n) => {
            let Some(pt) = app.disks.parts.iter().find(|x| x.disk == d && x.number == n).cloned() else { return };
            widgets::card(ui).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(kind_name(l, &pt)).size(18.0).strong());
                ui.label(RichText::new(format!(
                    "{:.1} {}   {}   {} {:.1} {}",
                    pt.size_gb, t(l, "GB", "ГБ"), pt.fs, t(l, "free", "свободно"), pt.free_gb, t(l, "GB", "ГБ")
                )).color(p.weak));
                ui.add_space(6.0);

                let Some(letter) = pt.letter else {
                    ui.label(t(l, "This is a system/service section. It is protected from changes here.", "Это системный или служебный раздел. Здесь он защищён от изменений."));
                    return;
                };

                // shrink
                ui.label(RichText::new(t(l, "Shrink (to create a new volume)", "Уменьшить (чтобы создать новый том)")).strong());
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut app.disks.shrink_gb).speed(1.0).suffix(format!(" {}", t(l, "GB", "ГБ"))));
                    for v in [10.0, 50.0, 100.0, 200.0] {
                        if ui.button(format!("{v:.0}")).clicked() {
                            app.disks.shrink_gb = v;
                        }
                    }
                    let ok = !busy && app.disks.shrink_gb >= 1.0 && app.disks.shrink_gb < pt.free_gb;
                    if ui.add_enabled(ok, egui::Button::new(t(l, "Shrink", "Уменьшить"))).clicked() {
                        let gb = app.disks.shrink_gb;
                        app.disks.refresh_after = true;
                        app.spawn(move |sh| disks::shrink(letter, gb, sh));
                    }
                });
                ui.add_space(6.0);

                // extend
                ui.label(RichText::new(t(l, "Extend (to merge with free space next to it)", "Расширить (объединить со свободным местом рядом)")).strong());
                if ui.add_enabled(!busy, egui::Button::new(t(l, "Extend to maximum", "Расширить до максимума"))).clicked() {
                    app.disks.refresh_after = true;
                    app.spawn(move |sh| disks::extend_max(letter, sh));
                }
                ui.add_space(6.0);

                // letter
                ui.label(RichText::new(t(l, "Change drive letter", "Сменить букву диска")).strong());
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut app.disks.new_letter).desired_width(36.0).char_limit(1));
                    let new = letter_from(&app.disks.new_letter);
                    if ui.add_enabled(!busy && new.is_some() && letter != system_letter(), egui::Button::new(t(l, "Apply", "Применить"))).clicked() {
                        if let Some(n) = new {
                            app.disks.refresh_after = true;
                            app.spawn(move |sh| disks::change_letter(letter, n, sh));
                        }
                    }
                });
                ui.add_space(6.0);

                // delete
                ui.label(RichText::new(t(l, "Delete volume (to merge: delete it, then extend the neighbour)", "Удалить том (для слияния: удалите, потом расширьте соседний)")).strong());
                ui.horizontal(|ui| {
                    widgets::toggle(ui, &mut app.disks.confirm_delete);
                    ui.label(t(l, "I understand all data will be lost", "Я понимаю, что все данные будут потеряны"));
                });
                let can = !busy && app.disks.confirm_delete && letter != system_letter();
                if widgets::danger_button(ui, &format!("{} {letter}:", t(l, "Delete", "Удалить")), can).clicked() {
                    app.disks.confirm_delete = false;
                    app.disks.refresh_after = true;
                    app.spawn(move |sh| disks::delete_volume(letter, sh));
                }
                if letter == system_letter() {
                    ui.label(RichText::new(t(l, "The Windows drive cannot be deleted or renamed here.", "Диск с Windows нельзя удалить или переименовать здесь.")).small().color(p.weak));
                }
            });
        }
        DiskSel::Free(d) => {
            widgets::card(ui).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(t(l, "Create a new volume", "Создать новый том")).size(18.0).strong());
                ui.horizontal(|ui| {
                    ui.label(t(l, "Size (0 = all free space):", "Размер (0 = всё свободное место):"));
                    ui.add(egui::DragValue::new(&mut app.disks.new_gb).speed(1.0).suffix(format!(" {}", t(l, "GB", "ГБ"))));
                });
                ui.horizontal(|ui| {
                    ui.label(t(l, "Name:", "Название:"));
                    ui.add(egui::TextEdit::singleline(&mut app.disks.new_label).desired_width(160.0));
                });
                if widgets::primary_button(ui, t(l, "Create volume", "Создать том"), !busy).clicked() {
                    let gb = if app.disks.new_gb >= 1.0 { Some(app.disks.new_gb) } else { None };
                    let label = app.disks.new_label.clone();
                    app.disks.refresh_after = true;
                    app.spawn(move |sh| disks::create_volume(d, gb, &label, sh));
                }
            });
        }
    }
}
