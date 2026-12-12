//! User settings, stored in %APPDATA%\WinSetup\settings.json
use crate::app::Tab;
use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub enum CardSize {
    Compact,
    Normal,
    Large,
}

impl CardSize {
    pub fn min_width(self) -> f32 {
        match self {
            CardSize::Compact => 215.0,
            CardSize::Normal => 250.0,
            CardSize::Large => 310.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub dark: bool,
    /// UI scale in percent (80..=160, step 10).
    pub scale_pct: u32,
    pub card_size: CardSize,
    pub sort_alpha: bool,
    pub start_tab: Tab,
    pub confirm_actions: bool,
    pub restore_point: bool,
    pub download_threads: usize,
    pub show_descriptions: bool,
    pub verify_signatures: bool,
    pub download_icons: bool,
    /// Needs restart. Off = frames are presented immediately (smoother mouse on some PCs).
    pub vsync: bool,
    /// Needs restart and a build with `--features wgpu`.
    pub use_wgpu: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::En,
            dark: true,
            scale_pct: 100,
            card_size: CardSize::Normal,
            sort_alpha: false,
            start_tab: Tab::Install,
            confirm_actions: true,
            restore_point: true,
            download_threads: 8,
            show_descriptions: true,
            verify_signatures: true,
            download_icons: true,
            vsync: false,
            use_wgpu: false,
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    let base = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    base.join("WinSetup")
}

fn path() -> PathBuf {
    app_data_dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) {
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, s);
        }
    }
    pub fn zoom(&self) -> f32 {
        self.scale_pct as f32 / 100.0
    }
}
