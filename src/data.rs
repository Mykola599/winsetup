//! Data model + loading. Data lives in JSON, so apps/tweaks can be added
//! without recompiling: put your own `data/apps.json` etc. next to the exe.
use crate::i18n::Lang;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize, Clone)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub category: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub desc_ru: String,
    /// Domain used to fetch the icon.
    #[serde(default)]
    pub site: String,
    /// Optional direct icon URL (overrides `site`).
    #[serde(default)]
    pub icon: Option<String>,
    /// File name looked up in the `apps` folder on the flash drive.
    #[serde(default)]
    pub local: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub silent: Vec<String>,
    #[serde(default)]
    pub winget: Option<String>,
}

impl AppEntry {
    pub fn desc(&self, l: Lang) -> &str {
        if l.is_ru() && !self.desc_ru.is_empty() { &self.desc_ru } else { &self.desc }
    }
}

#[derive(Deserialize, Clone)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Action {
    Reg {
        hive: String,
        path: String,
        name: String,
        kind: String,
        value: serde_json::Value,
        #[serde(default)]
        undo: Option<serde_json::Value>,
    },
    Cmd {
        run: String,
        #[serde(default)]
        undo: Option<String>,
    },
}

#[derive(Deserialize, Clone)]
pub struct Tweak {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_ru: String,
    pub category: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub desc_ru: String,
    #[serde(default)]
    pub advanced: bool,
    pub actions: Vec<Action>,
}

impl Tweak {
    pub fn name(&self, l: Lang) -> &str {
        if l.is_ru() && !self.name_ru.is_empty() { &self.name_ru } else { &self.name }
    }
    pub fn desc(&self, l: Lang) -> &str {
        if l.is_ru() && !self.desc_ru.is_empty() { &self.desc_ru } else { &self.desc }
    }
}

#[derive(Deserialize, Clone)]
pub struct AppxEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_ru: String,
    pub category: String,
    pub package: String,
}

impl AppxEntry {
    pub fn name(&self, l: Lang) -> &str {
        if l.is_ru() && !self.name_ru.is_empty() { &self.name_ru } else { &self.name }
    }
}

#[derive(Deserialize, Clone)]
pub struct Preset {
    #[allow(dead_code)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_ru: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub desc_ru: String,
    #[serde(default)]
    pub color: [u8; 3],
    #[serde(default)]
    pub apps: Vec<String>,
    #[serde(default)]
    pub tweaks: Vec<String>,
}

impl Preset {
    pub fn name(&self, l: Lang) -> &str {
        if l.is_ru() && !self.name_ru.is_empty() { &self.name_ru } else { &self.name }
    }
    pub fn desc(&self, l: Lang) -> &str {
        if l.is_ru() && !self.desc_ru.is_empty() { &self.desc_ru } else { &self.desc }
    }
}

pub struct Data {
    pub apps: Vec<AppEntry>,
    pub tweaks: Vec<Tweak>,
    pub appx: Vec<AppxEntry>,
    pub presets: Vec<Preset>,
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_default()
}

/// Prefer `<exe dir>/data/<file>`, fall back to the embedded copy.
fn load<T: for<'de> Deserialize<'de>>(file: &str, embedded: &str) -> Vec<T> {
    let external = exe_dir().join("data").join(file);
    if let Ok(s) = std::fs::read_to_string(&external) {
        if let Ok(v) = serde_json::from_str(&s) {
            return v;
        }
    }
    serde_json::from_str(embedded).unwrap_or_default()
}

impl Data {
    pub fn load() -> Self {
        Self {
            apps: load("apps.json", include_str!("../data/apps.json")),
            tweaks: load("tweaks.json", include_str!("../data/tweaks.json")),
            appx: load("appx.json", include_str!("../data/appx.json")),
            presets: load("presets.json", include_str!("../data/presets.json")),
        }
    }
}

pub fn categories<'a>(items: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for c in items {
        if !v.iter().any(|x| x == c) {
            v.push(c.to_string());
        }
    }
    v
}
