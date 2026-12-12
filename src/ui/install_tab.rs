use super::widgets;
use crate::app::App;
use crate::data::categories;
use crate::i18n::{cat, t};
use crate::actions::ConfirmKind;
use crate::search;
use crate::theme::{ACCENT, ORANGE};
use eframe::egui::{self, vec2, Frame, Margin, Rect, RichText};

const GAP: f32 = 10.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let l = app.lang();
    let p = widgets::pal(ui);
    let cats = categories(app.data.apps.iter().map(|a| a.category.as_str()));

    // ---- left: categories
    egui::SidePanel::left("install_cats").exact_width(190.0).resizable(false).frame(Frame::none()).show_inside(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let total = app.data.apps.len();
            if widgets::side_item(ui, &cat(l, "All"), total, app.category == "All").clicked() {
                app.category = "All".into();
            }
            for c in &cats {
                let n = app.data.apps.iter().filter(|a| &a.category == c).count();
                if widgets::side_item(ui, &cat(l, c), n, &app.category == c).clicked() {
                    app.category = c.clone();
                }
            }
        });
    });

    // ---- bottom: action bar
    egui::TopBottomPanel::bottom("install_bar")
        .frame(Frame::none().inner_margin(Margin { left: 16.0, top: 10.0, ..Default::default() }))
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                let busy = app.shared.is_busy();
                let n = app.sel_apps.len();
                if widgets::primary_button(ui, &format!("{} ({n})", t(l, "Install selected", "Установить выбранное")), !busy && n > 0).clicked() {
                    app.request(ConfirmKind::Install);
                }
                if ui.add_enabled(n > 0, egui::Button::new(t(l, "Clear selection", "Сбросить выбор"))).clicked() {
                    app.sel_apps.clear();
                }
                let note = match &app.local_dir() {
                    Some(d) => format!("{} {}", t(l, "Offline installers:", "Установщики с флешки:"), d.display()),
                    None => t(l, "Downloads from official sources, winget as fallback", "Скачивание с официальных сайтов, запасной вариант — winget").to_string(),
                };
                ui.label(RichText::new(note).small().color(p.weak));
            });
        });

    // ---- center: search + grid
    egui::CentralPanel::default()
        .frame(Frame::none().inner_margin(Margin { left: 16.0, ..Default::default() }))
        .show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::search_box(ui, &mut app.search, t(l, "Search programs...", "Поиск программ..."), 360.0);
                if !app.search.is_empty() && ui.button("x").clicked() {
                    app.search.clear();
                }
            });

            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let avail = ui.available_width();
                let min_card = app.settings.card_size.min_width();
                let cols = (((avail + GAP) / (min_card + GAP)).floor() as usize).max(1);
                let w = (avail - GAP * (cols as f32 - 1.0)) / cols as f32;

                let filter = app.search.clone();
                let cat_sel = app.category.clone();
                let mut shown = 0usize;
                {
                    let apps = &app.data.apps;
                    let sel = &mut app.sel_apps;
                    let icons = &app.icons;
                    let show_desc = app.settings.show_descriptions;
                    let sort_alpha = app.settings.sort_alpha;
                    for c in categories(apps.iter().map(|a| a.category.as_str())) {
                        if cat_sel != "All" && cat_sel != c {
                            continue;
                        }
                        let mut items: Vec<_> = apps
                            .iter()
                            .filter(|a| a.category == c && widgets::matches(&filter, &[a.name.as_str(), a.desc.as_str(), a.desc_ru.as_str()]))
                            .collect();
                        if sort_alpha {
                            items.sort_by_key(|a| a.name.to_lowercase());
                        }
                        if items.is_empty() {
                            continue;
                        }
                        shown += items.len();
                        ui.add_space(4.0);
                        ui.label(RichText::new(cat(l, &c)).size(18.0).strong());
                        for row in items.chunks(cols) {
                            // only rows that are on screen are drawn (keeps scrolling light)
                            let top = ui.next_widget_position();
                            let row_rect = Rect::from_min_size(top, vec2(avail, widgets::CARD_H));
                            if !ui.is_rect_visible(row_rect.expand2(vec2(0.0, 250.0))) {
                                ui.allocate_space(vec2(avail, widgets::CARD_H));
                                continue;
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = GAP;
                                for a in row {
                                    let on = sel.contains(&a.id);
                                    let desc = if show_desc { a.desc(l) } else { "" };
                                    if widgets::app_card(ui, w, on, icons.get(&a.id), &a.name, desc).clicked() {
                                        if on { sel.remove(&a.id); } else { sel.insert(a.id.clone()); }
                                    }
                                }
                            });
                        }
                    }
                }

                // ---- web search for programs that are not in the list
                if search::clean_query(&app.search).chars().count() >= 2 {
                    ui.add_space(14.0);
                    web_search_block(app, ui, l, shown);
                } else if shown == 0 {
                    ui.add_space(20.0);
                    ui.label(RichText::new(t(l, "Nothing here", "Здесь пусто")).color(p.weak));
                }
                ui.add_space(20.0);
            });
        });
}

fn web_search_block(app: &mut App, ui: &mut egui::Ui, l: crate::i18n::Lang, shown: usize) {
    let p = widgets::pal(ui);
    let (loading, done, query, error, hits) = {
        let w = app.web.lock().unwrap();
        (w.loading, w.done, w.query.clone(), w.error.clone(), w.hits.clone())
    };
    let mut to_add: Option<(String, String)> = None;

    widgets::card(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let title = if shown == 0 {
            t(l, "Not in the list? Search all programs on the internet", "Нет в списке? Найти среди всех программ в интернете")
        } else {
            t(l, "Looking for something else?", "Ищете что-то другое?")
        };
        ui.label(RichText::new(title).size(17.0).strong());
        ui.label(RichText::new(t(l,
            "Searches the winget catalog (thousands of programs from Microsoft's package manager).",
            "Поиск по каталогу winget — тысячи программ из менеджера пакетов Microsoft.")).color(p.weak));
        ui.horizontal(|ui| {
            let can = !loading && !app.shared.is_busy();
            let label = format!("{} \"{}\"", t(l, "Search for", "Искать"), search::clean_query(&app.search));
            if widgets::primary_button(ui, &label, can).clicked() {
                let web = app.web.clone();
                let q = app.search.clone();
                {
                    let mut w = web.lock().unwrap();
                    w.loading = true;
                    w.done = false;
                    w.error = None;
                    w.hits.clear();
                    w.query = q.clone();
                }
                std::thread::spawn(move || {
                    let r = search::search(&q);
                    let mut w = web.lock().unwrap();
                    w.loading = false;
                    w.done = true;
                    match r {
                        Ok(h) => w.hits = h,
                        Err(e) => w.error = Some(e),
                    }
                });
            }
            if loading {
                ui.spinner();
                ui.label(t(l, "Searching...", "Ищу..."));
            }
        });

        if let Some(e) = error {
            ui.colored_label(ORANGE, format!("{} {e}", t(l, "winget error:", "Ошибка winget:")));
        }
        if done && !loading && hits.is_empty() {
            ui.label(format!("{} \"{}\"", t(l, "Nothing found for", "Ничего не найдено по запросу"), query));
        }
        if !hits.is_empty() {
            ui.separator();
            for h in &hits {
                let key = format!("winget:{}", h.id);
                let added = app.sel_apps.contains(&key);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&h.name).strong());
                        ui.label(RichText::new(format!("{}  {}", h.id, h.version)).small().color(p.weak));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if added {
                            ui.label(RichText::new(t(l, "Added", "Добавлено")).color(ACCENT));
                        } else if ui.button(t(l, "Add", "Добавить")).clicked() {
                            to_add = Some((h.name.clone(), h.id.clone()));
                        }
                    });
                });
            }
        }
    });

    if let Some((n, id)) = to_add {
        app.add_found(&n, &id);
    }
}
