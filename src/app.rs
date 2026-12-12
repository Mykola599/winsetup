use crate::actions::ConfirmKind;
use crate::data::{AppEntry, Data};
use crate::disks::{self, Disk, Part};
use crate::i18n::Lang;
use crate::icons;
use crate::install;
use crate::perf;
use crate::search::SearchState;
use crate::settings::Settings;
use crate::shared::Shared;
use crate::system::{self, SysState};
use crate::theme;
use crate::ui;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize, Debug)]
pub enum Tab {
    Install,
    Presets,
    Tweaks,
    Debloat,
    Disks,
    System,
    Settings,
}

#[derive(Clone, Copy, PartialEq)]
pub enum DiskSel {
    Part(u32, u32),
    Free(u32),
}

pub struct DisksState {
    pub disks: Vec<Disk>,
    pub parts: Vec<Part>,
    pub requested: bool,
    pub loading: Arc<std::sync::atomic::AtomicBool>,
    pub result: Arc<Mutex<Option<(Vec<Disk>, Vec<Part>)>>>,
    pub sel: Option<DiskSel>,
    pub shrink_gb: f64,
    pub new_gb: f64,
    pub new_label: String,
    pub new_letter: String,
    pub confirm_delete: bool,
    pub refresh_after: bool,
}

pub struct App {
    pub tab: Tab,
    pub data: Data,
    pub settings: Settings,
    pub shared: Arc<Shared>,
    pub search: String,
    pub category: String,
    pub sel_apps: HashSet<String>,
    pub sel_tweaks: HashSet<String>,
    pub sel_appx: HashSet<String>,
    pub icons: HashMap<String, PathBuf>,
    pub icons_pending: Arc<AtomicUsize>,
    icons_scan_at: Instant,
    pub local_dir: Arc<Mutex<Option<PathBuf>>>,
    pub disks: DisksState,
    pub web: Arc<Mutex<SearchState>>,
    pub sys: Arc<Mutex<SysState>>,
    pub perf: perf::Sampler,
    pub ui_ms: f32,
    pub frame_ms: f32,
    pub confirm: Option<ConfirmKind>,
    pub show_log: bool,
    applied: (bool, u32),
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let settings = Settings::load();
        theme::apply(&cc.egui_ctx, settings.dark, settings.zoom());

        let data = Data::load();
        let icons_pending = Arc::new(AtomicUsize::new(0));
        if settings.download_icons {
            icons::spawn_download(&data.apps, icons_pending.clone());
        }

        // scanning all drive letters can block for a while: do it off the UI thread
        let local_dir = Arc::new(Mutex::new(None));
        {
            let slot = local_dir.clone();
            std::thread::spawn(move || {
                perf::lower_thread_priority();
                let found = install::find_local_apps_dir();
                if let Ok(mut g) = slot.lock() {
                    *g = found;
                }
            });
        }

        Self {
            tab: settings.start_tab,
            applied: (settings.dark, settings.scale_pct),
            icons: icons::scan(),
            icons_pending,
            icons_scan_at: Instant::now(),
            data,
            settings,
            shared: Arc::new(Shared::default()),
            search: String::new(),
            category: "All".into(),
            sel_apps: HashSet::new(),
            sel_tweaks: HashSet::new(),
            sel_appx: HashSet::new(),
            local_dir,
            disks: DisksState {
                disks: vec![],
                parts: vec![],
                requested: false,
                loading: Arc::new(Default::default()),
                result: Arc::new(Mutex::new(None)),
                sel: None,
                shrink_gb: 50.0,
                new_gb: 0.0,
                new_label: "Data".into(),
                new_letter: String::new(),
                confirm_delete: false,
                refresh_after: false,
            },
            web: Arc::new(Mutex::new(SearchState::default())),
            sys: Arc::new(Mutex::new(SysState::default())),
            perf: perf::Sampler::new(),
            ui_ms: 0.0,
            frame_ms: 0.0,
            confirm: None,
            show_log: false,
        }
    }

    pub fn lang(&self) -> Lang {
        self.settings.lang
    }

    pub fn local_dir(&self) -> Option<PathBuf> {
        self.local_dir.lock().ok().and_then(|g| g.clone())
    }

    /// Runs a job on a worker thread (one at a time).
    pub fn spawn<F: FnOnce(&Shared) + Send + 'static>(&mut self, f: F) {
        if self.shared.busy.swap(true, Ordering::SeqCst) {
            return;
        }
        self.show_log = true;
        let sh = self.shared.clone();
        std::thread::spawn(move || {
            f(&sh);
            sh.log(sh.t("-- finished --", "-- готово --"));
            sh.busy.store(false, Ordering::SeqCst);
        });
    }

    /// Loads disks in the background (PowerShell is slow, never block the UI with it).
    pub fn refresh_disks(&mut self) {
        self.disks.requested = true;
        if self.disks.loading.swap(true, Ordering::SeqCst) {
            return;
        }
        let loading = self.disks.loading.clone();
        let result = self.disks.result.clone();
        std::thread::spawn(move || {
            perf::lower_thread_priority();
            let r = disks::list();
            if let Ok(mut g) = result.lock() {
                *g = Some(r);
            }
            loading.store(false, Ordering::SeqCst);
        });
    }

    pub fn load_sys_info(&mut self) {
        {
            let mut s = self.sys.lock().unwrap();
            if s.requested {
                return;
            }
            s.requested = true;
            s.loading = true;
        }
        let state = self.sys.clone();
        std::thread::spawn(move || {
            perf::lower_thread_priority();
            let info = system::fetch_info();
            let mut s = state.lock().unwrap();
            s.info = info;
            s.loading = false;
        });
    }

    /// Adds a program found through winget search to the list and selects it.
    pub fn add_found(&mut self, name: &str, id: &str) {
        let key = format!("winget:{id}");
        if !self.data.apps.iter().any(|a| a.id == key) {
            self.data.apps.push(AppEntry {
                id: key.clone(),
                name: name.to_string(),
                category: "Found".into(),
                desc: id.to_string(),
                desc_ru: id.to_string(),
                site: String::new(),
                icon: None,
                local: None,
                url: None,
                silent: vec![],
                winget: Some(id.to_string()),
            });
        }
        self.sel_apps.insert(key);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // minimized: do nothing and do not spin
        if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            std::thread::sleep(Duration::from_millis(150));
            return;
        }

        let t0 = Instant::now();
        let dt = ctx.input(|i| i.unstable_dt) * 1000.0;
        if dt < 100.0 {
            // gaps longer than that are just idle time, not slow frames
            self.frame_ms = if self.frame_ms == 0.0 { dt } else { self.frame_ms * 0.9 + dt * 0.1 };
        }

        if self.applied != (self.settings.dark, self.settings.scale_pct) {
            theme::apply(ctx, self.settings.dark, self.settings.zoom());
            self.applied = (self.settings.dark, self.settings.scale_pct);
            self.settings.save();
        }
        self.shared.ru.store(self.settings.lang.is_ru(), Ordering::Relaxed);

        // finished disk query?
        let fresh = self.disks.result.lock().ok().and_then(|mut r| r.take());
        if let Some((d, p)) = fresh {
            self.disks.disks = d;
            self.disks.parts = p;
            self.disks.sel = None;
        }
        // after a disk operation finished, reload the map
        if self.disks.refresh_after && !self.shared.is_busy() {
            self.disks.refresh_after = false;
            self.refresh_disks();
        }

        // pick up freshly downloaded icons
        let loading_icons = self.icons_pending.load(Ordering::Relaxed) > 0;
        if loading_icons && self.icons_scan_at.elapsed() > Duration::from_millis(1500) {
            self.icons = icons::scan();
            self.icons_scan_at = Instant::now();
        }

        // repaint only when something is actually changing in the background
        let web_loading = self.web.lock().map(|w| w.loading).unwrap_or(false);
        let sys_loading = self.sys.lock().map(|s| s.loading).unwrap_or(false);
        if self.shared.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(120));
        } else if loading_icons || web_loading || sys_loading || self.disks.loading.load(Ordering::Relaxed) {
            ctx.request_repaint_after(Duration::from_millis(400));
        }
        if self.tab == Tab::System {
            self.perf.tick();
            ctx.request_repaint_after(Duration::from_secs(2));
        }

        ui::top_bar(self, ctx);
        ui::log_panel(self, ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().inner_margin(egui::Margin::same(16.0)))
            .show(ctx, |ui| match self.tab {
                Tab::Install => ui::install_tab::show(self, ui),
                Tab::Presets => ui::presets_tab::show(self, ui),
                Tab::Tweaks => ui::tweaks_tab::show(self, ui),
                Tab::Debloat => ui::debloat_tab::show(self, ui),
                Tab::Disks => ui::disks_tab::show(self, ui),
                Tab::System => ui::system_tab::show(self, ui),
                Tab::Settings => ui::settings_tab::show(self, ui),
            });
        ui::confirm_dialog(self, ctx);
        self.ui_ms = self.ui_ms * 0.9 + t0.elapsed().as_secs_f32() * 1000.0 * 0.1;
    }
}
