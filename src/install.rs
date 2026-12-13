//! Install flow per app: flash drive -> direct download -> winget.
use crate::data::{AppEntry, AppxEntry};
use crate::download;
use crate::shared::Shared;
use crate::sys;
use std::path::{Path, PathBuf};

/// Folder with offline installers: `<exe dir>\apps`, else `<drive>:\WinSetup\apps` on any drive.
pub fn find_local_apps_dir() -> Option<PathBuf> {
    let d = crate::data::exe_dir().join("apps");
    if d.is_dir() {
        return Some(d);
    }
    for l in b'C'..=b'Z' {
        let d = PathBuf::from(format!("{}:\\WinSetup\\apps", l as char));
        if d.is_dir() {
            return Some(d);
        }
    }
    None
}

pub fn install_app(app: &AppEntry, local_dir: Option<&Path>, threads: usize, verify: bool, sh: &Shared) {
    sh.log(format!("== {}", app.name));

    // 1) offline installer from the flash drive
    if let (Some(dir), Some(file)) = (local_dir, app.local.as_ref()) {
        let p = dir.join(file);
        if p.is_file() {
            sh.log(sh.t("  using offline installer", "  беру установщик с флешки"));
            if run_installer(&p, &app.silent, sh) {
                return;
            }
        }
    }

    // 2) direct download from the publisher
    if let Some(url) = app.url.as_ref() {
        let file = app.local.clone().unwrap_or_else(|| format!("{}.exe", app.id));
        let dest = std::env::temp_dir().join("winsetup").join(file);
        sh.log(sh.t("  downloading...", "  скачиваю..."));
        match download::fetch(url, &dest, threads, sh) {
            Ok(()) => {
                if verify && !signature_valid(&dest) {
                    sh.log(sh.t(
                        "  file has no valid digital signature, NOT running it",
                        "  у файла нет действительной цифровой подписи, не запускаю",
                    ));
                    let _ = std::fs::remove_file(&dest);
                } else if run_installer(&dest, &app.silent, sh) {
                    let _ = std::fs::remove_file(&dest);
                    return;
                }
            }
            Err(e) => sh.log(format!("{} {e}", sh.t("  download failed:", "  ошибка загрузки:"))),
        }
    }

    // 3) winget (verifies the package hash itself)
    if let Some(id) = app.winget.as_ref() {
        sh.log(sh.t("  installing through winget...", "  ставлю через winget..."));
        let st = sys::hidden_low("winget")
            .args(["install", "--id", id, "-e", "--silent",
                   "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"])
            .status();
        match st {
            Ok(s) if s.success() => sh.log(sh.t("  done", "  готово")),
            Ok(s) => sh.log(format!("{} {:?}", sh.t("  winget failed, code", "  winget завершился с ошибкой, код"), s.code())),
            Err(e) => sh.log(format!("{} {e}", sh.t("  winget is not available:", "  winget недоступен:"))),
        }
    } else {
        sh.log(sh.t("  no working source", "  нет рабочего источника"));
    }
}

pub fn signature_valid(path: &Path) -> bool {
    let p = path.to_string_lossy().replace('\'', "''");
    sys::ps(&format!("(Get-AuthenticodeSignature -LiteralPath '{p}').Status"))
        .map(|s| s.trim() == "Valid")
        .unwrap_or(false)
}

fn run_installer(path: &Path, silent: &[String], sh: &Shared) -> bool {
    let is_msi = path.extension().map(|e| e.eq_ignore_ascii_case("msi")).unwrap_or(false);
    let status = if is_msi {
        sys::hidden_low("msiexec").arg("/i").arg(path).args(["/qn", "/norestart"]).status()
    } else {
        sys::hidden_low(&path.to_string_lossy()).args(silent).status()
    };
    match status {
        Ok(s) if s.success() => {
            sh.log(sh.t("  installed", "  установлено"));
            true
        }
        Ok(s) => {
            sh.log(format!("{} {:?}", sh.t("  installer exit code", "  установщик вернул код"), s.code()));
            false
        }
        Err(e) => {
            sh.log(format!("{} {e}", sh.t("  cannot start installer:", "  не удалось запустить установщик:")));
            false
        }
    }
}

fn package_ok(p: &str) -> bool {
    !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '*')
}

pub fn remove_appx(e: &AppxEntry, sh: &Shared) {
    sh.log(format!("== {} {}", sh.t("remove", "удаляю"), e.name));
    if !package_ok(&e.package) {
        sh.log("  bad package name");
        return;
    }
    let script = format!(
        "Get-AppxPackage -AllUsers '*{p}*' | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; \
         Get-AppxProvisionedPackage -Online | Where-Object DisplayName -like '*{p}*' | \
         Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue",
        p = e.package
    );
    match sys::ps(&script) {
        Ok(_) => sh.log(sh.t("  removed", "  удалено")),
        Err(er) => sh.log(format!("  error: {er}")),
    }
}

pub fn install_appx(e: &AppxEntry, sh: &Shared) {
    sh.log(format!("== {} {}", sh.t("restore", "восстанавливаю"), e.name));
    if !package_ok(&e.package) {
        return;
    }
    let script = format!(
        "Get-AppxPackage -AllUsers '*{}*' | ForEach-Object {{ Add-AppxPackage -DisableDevelopmentMode \
         -Register \"$($_.InstallLocation)\\AppXManifest.xml\" -ErrorAction SilentlyContinue }}",
        e.package
    );
    match sys::ps(&script) {
        Ok(_) => sh.log(sh.t("  done", "  готово")),
        Err(er) => sh.log(format!("  error: {er}")),
    }
}
