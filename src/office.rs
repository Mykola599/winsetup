//! Microsoft Office deployment through Microsoft's own Office Deployment Tool (setup.exe).
//! Nothing here activates Office: a license is the user's own (account sign-in or purchased key).
use crate::download;
use crate::install::signature_valid;
use crate::shared::Shared;
use crate::sys;
use std::collections::HashSet;
use std::path::PathBuf;

const ODT_URL: &str = "https://officecdn.microsoft.com/pr/wsus/setup.exe";

#[derive(Clone, Copy, PartialEq)]
pub enum Family {
    M365,
    Retail2024,
    Ltsc2024,
    Retail2021,
    Ltsc2021,
    Ltsc2019,
}

impl Family {
    /// Perpetual editions are tied to their own channel; Microsoft 365 lets you choose.
    pub fn channel_fixed(self) -> Option<&'static str> {
        match self {
            Family::M365 => None,
            Family::Retail2024 | Family::Retail2021 => Some("Current"),
            Family::Ltsc2024 => Some("PerpetualVL2024"),
            Family::Ltsc2021 => Some("PerpetualVL2021"),
            Family::Ltsc2019 => Some("PerpetualVL2019"),
        }
    }
    pub fn project(self) -> Option<&'static str> {
        match self {
            Family::M365 => Some("ProjectProRetail"),
            Family::Ltsc2024 => Some("ProjectPro2024Volume"),
            Family::Ltsc2021 => Some("ProjectPro2021Volume"),
            Family::Ltsc2019 => Some("ProjectPro2019Volume"),
            _ => None,
        }
    }
    pub fn visio(self) -> Option<&'static str> {
        match self {
            Family::M365 => Some("VisioProRetail"),
            Family::Ltsc2024 => Some("VisioPro2024Volume"),
            Family::Ltsc2021 => Some("VisioPro2021Volume"),
            Family::Ltsc2019 => Some("VisioPro2019Volume"),
            _ => None,
        }
    }
    pub fn is_volume(self) -> bool {
        matches!(self, Family::Ltsc2024 | Family::Ltsc2021 | Family::Ltsc2019)
    }
    pub fn title(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Family::M365, _) => "Microsoft 365",
            (Family::Retail2024, false) => "Office 2024 (one-time purchase)",
            (Family::Retail2024, true) => "Office 2024 (разовая покупка)",
            (Family::Ltsc2024, false) => "Office LTSC 2024 (volume license)",
            (Family::Ltsc2024, true) => "Office LTSC 2024 (корпоративная лицензия)",
            (Family::Retail2021, false) => "Office 2021 (one-time purchase)",
            (Family::Retail2021, true) => "Office 2021 (разовая покупка)",
            (Family::Ltsc2021, false) => "Office LTSC 2021 (volume license)",
            (Family::Ltsc2021, true) => "Office LTSC 2021 (корпоративная лицензия)",
            (Family::Ltsc2019, false) => "Office 2019 (volume license)",
            (Family::Ltsc2019, true) => "Office 2019 (корпоративная лицензия)",
        }
    }
}

pub struct Suite {
    pub id: &'static str,
    pub en: &'static str,
    pub ru: &'static str,
    pub family: Family,
}

pub const SUITES: &[Suite] = &[
    Suite { id: "O365ProPlusRetail", en: "Microsoft 365 Apps for enterprise", ru: "Приложения Microsoft 365 для предприятий", family: Family::M365 },
    Suite { id: "O365BusinessRetail", en: "Microsoft 365 Apps for business", ru: "Приложения Microsoft 365 для бизнеса", family: Family::M365 },
    Suite { id: "O365HomePremRetail", en: "Microsoft 365 Family / Personal", ru: "Microsoft 365 для семьи / Personal", family: Family::M365 },
    Suite { id: "Home2024Retail", en: "Office Home 2024", ru: "Office для дома 2024", family: Family::Retail2024 },
    Suite { id: "HomeBusiness2024Retail", en: "Office Home & Business 2024", ru: "Office для дома и бизнеса 2024", family: Family::Retail2024 },
    Suite { id: "Professional2024Retail", en: "Office Professional 2024", ru: "Office Professional 2024", family: Family::Retail2024 },
    Suite { id: "ProPlus2024Volume", en: "Office LTSC Professional Plus 2024", ru: "Office LTSC Professional Plus 2024", family: Family::Ltsc2024 },
    Suite { id: "Standard2024Volume", en: "Office LTSC Standard 2024", ru: "Office LTSC Standard 2024", family: Family::Ltsc2024 },
    Suite { id: "HomeStudent2021Retail", en: "Office Home & Student 2021", ru: "Office для дома и учёбы 2021", family: Family::Retail2021 },
    Suite { id: "HomeBusiness2021Retail", en: "Office Home & Business 2021", ru: "Office для дома и бизнеса 2021", family: Family::Retail2021 },
    Suite { id: "Professional2021Retail", en: "Office Professional 2021", ru: "Office Professional 2021", family: Family::Retail2021 },
    Suite { id: "ProPlus2021Volume", en: "Office LTSC Professional Plus 2021", ru: "Office LTSC Professional Plus 2021", family: Family::Ltsc2021 },
    Suite { id: "Standard2021Volume", en: "Office LTSC Standard 2021", ru: "Office LTSC Standard 2021", family: Family::Ltsc2021 },
    Suite { id: "ProPlus2019Volume", en: "Office Professional Plus 2019", ru: "Office Professional Plus 2019", family: Family::Ltsc2019 },
    Suite { id: "Standard2019Volume", en: "Office Standard 2019", ru: "Office Standard 2019", family: Family::Ltsc2019 },
];

pub struct AppItem {
    pub id: &'static str,
    pub en: &'static str,
    pub ru: &'static str,
}

pub const APPS: &[AppItem] = &[
    AppItem { id: "Word", en: "Word", ru: "Word" },
    AppItem { id: "Excel", en: "Excel", ru: "Excel" },
    AppItem { id: "PowerPoint", en: "PowerPoint", ru: "PowerPoint" },
    AppItem { id: "Outlook", en: "Outlook", ru: "Outlook" },
    AppItem { id: "OutlookForWindows", en: "Outlook (new)", ru: "Outlook (новый)" },
    AppItem { id: "OneNote", en: "OneNote", ru: "OneNote" },
    AppItem { id: "Access", en: "Access", ru: "Access" },
    AppItem { id: "Publisher", en: "Publisher", ru: "Publisher" },
    AppItem { id: "Teams", en: "Teams", ru: "Teams" },
    AppItem { id: "OneDrive", en: "OneDrive", ru: "OneDrive" },
    AppItem { id: "Lync", en: "Skype for Business", ru: "Skype для бизнеса" },
];

pub struct Channel {
    pub id: &'static str,
    pub en: &'static str,
    pub ru: &'static str,
}

pub const CHANNELS: &[Channel] = &[
    Channel { id: "Current", en: "Current (monthly)", ru: "Текущий (ежемесячный)" },
    Channel { id: "MonthlyEnterprise", en: "Monthly Enterprise", ru: "Ежемесячный корпоративный" },
    Channel { id: "SemiAnnual", en: "Semi-annual", ru: "Полугодовой" },
];

pub const LANGS: &[(&str, &str)] = &[
    ("en-us", "English"),
    ("ru-ru", "Русский"),
    ("uk-ua", "Українська"),
    ("de-de", "Deutsch"),
    ("fr-fr", "Français"),
    ("es-es", "Español"),
    ("it-it", "Italiano"),
    ("pt-br", "Português (Brasil)"),
    ("pt-pt", "Português (Portugal)"),
    ("pl-pl", "Polski"),
    ("cs-cz", "Čeština"),
    ("sk-sk", "Slovenčina"),
    ("hu-hu", "Magyar"),
    ("ro-ro", "Română"),
    ("bg-bg", "Български"),
    ("sr-latn-rs", "Srpski"),
    ("hr-hr", "Hrvatski"),
    ("sl-si", "Slovenščina"),
    ("lt-lt", "Lietuvių"),
    ("lv-lv", "Latviešu"),
    ("et-ee", "Eesti"),
    ("fi-fi", "Suomi"),
    ("sv-se", "Svenska"),
    ("da-dk", "Dansk"),
    ("nb-no", "Norsk"),
    ("nl-nl", "Nederlands"),
    ("el-gr", "Ελληνικά"),
    ("tr-tr", "Türkçe"),
    ("kk-kz", "Қазақша"),
    ("he-il", "עברית"),
    ("ar-sa", "العربية"),
    ("hi-in", "हिन्दी"),
    ("th-th", "ไทย"),
    ("vi-vn", "Tiếng Việt"),
    ("id-id", "Indonesia"),
    ("zh-cn", "中文 (简体)"),
    ("zh-tw", "中文 (繁體)"),
    ("ja-jp", "日本語"),
    ("ko-kr", "한국어"),
];

#[derive(Clone)]
pub struct OfficeState {
    pub suite: usize,
    pub project: bool,
    pub visio: bool,
    pub x64: bool,
    pub channel: usize,
    pub langs: HashSet<String>,
    /// App IDs that are NOT installed.
    pub excluded: HashSet<String>,
    pub silent: bool,
    pub remove_msi: bool,
    pub folder: String,
    pub key: String,
    pub show_xml: bool,
}

impl OfficeState {
    pub fn new(ru: bool) -> Self {
        let mut langs = HashSet::new();
        langs.insert(if ru { "ru-ru" } else { "en-us" }.to_string());
        let excluded = ["Access", "Publisher", "Teams", "OneDrive", "Lync", "OutlookForWindows"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        Self {
            suite: 0,
            project: false,
            visio: false,
            x64: true,
            channel: 0,
            langs,
            excluded,
            silent: false,
            remove_msi: false,
            folder: String::new(),
            key: String::new(),
            show_xml: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Install,
    Download,
    Remove,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Install,
    Download,
    Remove,
    RepairQuick,
    RepairFull,
    Update,
    Status,
    Key,
}

pub fn default_folder() -> String {
    let base = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".into());
    format!("{base}\\Downloads\\OfficeFiles")
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Builds the configuration.xml that Microsoft's Office Deployment Tool understands.
pub fn build_config(st: &OfficeState, mode: Mode) -> String {
    let suite = &SUITES[st.suite.min(SUITES.len() - 1)];
    let fam = suite.family;
    let channel = fam.channel_fixed().unwrap_or(CHANNELS[st.channel.min(CHANNELS.len() - 1)].id);
    let mut s = String::from("<Configuration>\n");

    if mode == Mode::Remove {
        s.push_str("  <Remove All=\"TRUE\" />\n");
    } else {
        let mut add = format!(
            "  <Add OfficeClientEdition=\"{}\" Channel=\"{}\"",
            if st.x64 { "64" } else { "32" },
            channel
        );
        let folder = st.folder.trim();
        let use_folder = match mode {
            Mode::Download => !folder.is_empty(),
            _ => !folder.is_empty() && std::path::Path::new(folder).join("Office").is_dir(),
        };
        if use_folder {
            add.push_str(&format!(" SourcePath=\"{}\"", xml_escape(folder)));
        }
        add.push_str(">\n");
        s.push_str(&add);

        let mut products: Vec<(&str, bool)> = vec![(suite.id, true)];
        if st.project {
            if let Some(p) = fam.project() {
                products.push((p, false));
            }
        }
        if st.visio {
            if let Some(v) = fam.visio() {
                products.push((v, false));
            }
        }
        for (id, is_suite) in products {
            s.push_str(&format!("    <Product ID=\"{id}\">\n"));
            if st.langs.is_empty() {
                s.push_str("      <Language ID=\"MatchOS\" />\n");
            } else {
                for (code, _) in LANGS {
                    if st.langs.contains(*code) {
                        s.push_str(&format!("      <Language ID=\"{code}\" />\n"));
                    }
                }
            }
            if is_suite {
                for a in APPS {
                    if st.excluded.contains(a.id) {
                        s.push_str(&format!("      <ExcludeApp ID=\"{}\" />\n", a.id));
                    }
                }
            }
            s.push_str("    </Product>\n");
        }
        s.push_str("  </Add>\n");
        s.push_str("  <Updates Enabled=\"TRUE\" />\n");
        if st.remove_msi {
            s.push_str("  <RemoveMSI />\n");
        }
        s.push_str("  <Property Name=\"FORCEAPPSHUTDOWN\" Value=\"TRUE\" />\n");
    }
    s.push_str(&format!(
        "  <Display Level=\"{}\" AcceptEULA=\"TRUE\" />\n",
        if st.silent { "None" } else { "Full" }
    ));
    s.push_str("</Configuration>\n");
    s
}

/// Downloads Microsoft's setup.exe (checks its signature), writes the config and runs it.
pub fn run(mode: Mode, st: &OfficeState, sh: &Shared) {
    sh.log(match mode {
        Mode::Install => sh.t("== Office: install", "== Office: установка"),
        Mode::Download => sh.t("== Office: download files", "== Office: скачивание файлов"),
        Mode::Remove => sh.t("== Office: remove", "== Office: удаление"),
    });
    let dir = std::env::temp_dir().join("winsetup").join("office");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        sh.log(format!("  error: {e}"));
        return;
    }
    let setup = dir.join("setup.exe");
    sh.log(sh.t("  downloading Microsoft Office Deployment Tool...", "  скачиваю Office Deployment Tool от Microsoft..."));
    if let Err(e) = download::fetch(ODT_URL, &setup, 1, sh) {
        sh.log(format!("{} {e}", sh.t("  download failed:", "  ошибка загрузки:")));
        return;
    }
    if !signature_valid(&setup) {
        sh.log(sh.t("  setup.exe has no valid digital signature, stopped", "  у setup.exe нет действительной подписи, остановлено"));
        let _ = std::fs::remove_file(&setup);
        return;
    }
    let cfg = dir.join("configuration.xml");
    if let Err(e) = std::fs::write(&cfg, build_config(st, mode)) {
        sh.log(format!("  error: {e}"));
        return;
    }
    let flag = if mode == Mode::Download { "/download" } else { "/configure" };
    sh.log(sh.t("  running Office setup (a window may appear)...", "  запускаю установщик Office (может появиться окно)..."));
    match sys::hidden(&setup.to_string_lossy()).arg(flag).arg(&cfg).status() {
        Ok(s) if s.success() => sh.log(sh.t("  done", "  готово")),
        Ok(s) => sh.log(format!("{} {:?}", sh.t("  setup finished with code", "  установщик завершился с кодом"), s.code())),
        Err(e) => sh.log(format!("  error: {e}")),
    }
}

fn office16() -> Option<PathBuf> {
    for var in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Ok(base) = std::env::var(var) {
            let p = PathBuf::from(base).join("Microsoft Office").join("Office16");
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    None
}

fn ospp(args: &[&str]) -> Option<String> {
    let vbs = office16()?.join("OSPP.VBS");
    if !vbs.is_file() {
        return None;
    }
    let out = sys::hidden("cscript").arg("//nologo").arg(&vbs).args(args).output().ok()?;
    let txt: String = String::from_utf8_lossy(&out.stdout).chars().filter(|c| *c != '\0').collect();
    Some(txt)
}

fn log_lines(sh: &Shared, txt: &str) {
    for l in txt.lines().map(str::trim).filter(|l| !l.is_empty()).take(40) {
        sh.log(format!("  {l}"));
    }
}

pub fn status(sh: &Shared) {
    sh.log(sh.t("== Office: license status", "== Office: состояние лицензии"));
    match ospp(&["/dstatus"]) {
        Some(t) => log_lines(sh, &t),
        None => sh.log(sh.t("  Office is not installed (Office16 folder not found)", "  Office не найден (нет папки Office16)")),
    }
}

/// Enters a product key the user bought and activates online with Microsoft.
pub fn input_key(key: &str, sh: &Shared) {
    sh.log(sh.t("== Office: product key", "== Office: ключ продукта"));
    let k = key.trim();
    if k.len() < 20 || k.len() > 40 || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        sh.log(sh.t("  the key format looks wrong", "  формат ключа выглядит неверно"));
        return;
    }
    let inpkey = format!("/inpkey:{k}");
    match ospp(&[inpkey.as_str()]) {
        Some(t) => log_lines(sh, &t),
        None => {
            sh.log(sh.t("  Office is not installed", "  Office не найден"));
            return;
        }
    }
    if let Some(t) = ospp(&["/act"]) {
        log_lines(sh, &t);
    }
}

fn c2r_dir() -> PathBuf {
    let base = std::env::var("CommonProgramFiles").unwrap_or_else(|_| "C:\\Program Files\\Common Files".into());
    PathBuf::from(base).join("microsoft shared").join("ClickToRun")
}

pub fn repair(full: bool, st: &OfficeState, sh: &Shared) {
    sh.log(sh.t("== Office: repair", "== Office: восстановление"));
    let exe = c2r_dir().join("OfficeClickToRun.exe");
    if !exe.is_file() {
        sh.log(sh.t("  Office (Click-to-Run) is not installed", "  Office (Click-to-Run) не найден"));
        return;
    }
    let culture = LANGS.iter().find(|(c, _)| st.langs.contains(*c)).map(|(c, _)| *c).unwrap_or("en-us");
    let status = sys::hidden(&exe.to_string_lossy())
        .arg("scenario=Repair")
        .arg(format!("platform={}", if st.x64 { "x64" } else { "x86" }))
        .arg(format!("culture={culture}"))
        .arg(format!("RepairType={}", if full { "FullRepair" } else { "QuickRepair" }))
        .arg("forceappshutdown=True")
        .arg("DisplayLevel=True")
        .status();
    match status {
        Ok(s) if s.success() => sh.log(sh.t("  done", "  готово")),
        Ok(s) => sh.log(format!("{} {:?}", sh.t("  finished with code", "  завершено с кодом"), s.code())),
        Err(e) => sh.log(format!("  error: {e}")),
    }
}

pub fn update(sh: &Shared) {
    sh.log(sh.t("== Office: update", "== Office: обновление"));
    let exe = c2r_dir().join("OfficeC2RClient.exe");
    if !exe.is_file() {
        sh.log(sh.t("  Office (Click-to-Run) is not installed", "  Office (Click-to-Run) не найден"));
        return;
    }
    match sys::hidden(&exe.to_string_lossy()).args(["/update", "user", "displaylevel=true"]).status() {
        Ok(_) => sh.log(sh.t("  update started", "  обновление запущено")),
        Err(e) => sh.log(format!("  error: {e}")),
    }
}
