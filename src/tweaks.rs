//! Applies / undoes tweaks: registry values and PowerShell commands.
use crate::data::{Action, Tweak};
use crate::i18n::Lang;
use crate::shared::Shared;
use crate::sys;
use serde_json::Value;
use winreg::enums::*;
use winreg::RegKey;

pub fn create_restore_point(sh: &Shared) {
    sh.log(sh.t("Creating restore point...", "Создаю точку восстановления..."));
    let r = sys::ps(
        "Enable-ComputerRestore -Drive $env:SystemDrive -ErrorAction SilentlyContinue; \
         Checkpoint-Computer -Description 'WinSetup' -RestorePointType MODIFY_SETTINGS",
    );
    match r {
        Ok(_) => sh.log(sh.t("  restore point created", "  точка восстановления создана")),
        Err(e) => sh.log(format!("{} {e}", sh.t("  restore point failed (Windows allows one per 24h):", "  не удалось (Windows разрешает одну точку в сутки):"))),
    }
}

pub fn run(t: &Tweak, undo: bool, sh: &Shared) {
    let lang = if sh.ru.load(std::sync::atomic::Ordering::Relaxed) { Lang::Ru } else { Lang::En };
    sh.log(format!("== {} {}", if undo { sh.t("undo", "откат") } else { sh.t("apply", "применяю") }, t.name(lang)));
    for a in &t.actions {
        let res = match a {
            Action::Reg { hive, path, name, kind, value, undo: u } => {
                let v: Option<&Value> = if undo { u.as_ref() } else { Some(value) };
                reg_apply(hive, path, name, kind, v)
            }
            Action::Cmd { run, undo: u } => {
                let cmd = if undo { u.as_deref() } else { Some(run.as_str()) };
                match cmd {
                    Some(c) => sys::ps(c).map(|_| ()),
                    None => Ok(()),
                }
            }
        };
        if let Err(e) = res {
            sh.log(format!("  error: {e}"));
        }
    }
}

fn reg_apply(hive: &str, path: &str, name: &str, kind: &str, val: Option<&Value>) -> Result<(), String> {
    let root = match hive {
        "HKLM" => RegKey::predef(HKEY_LOCAL_MACHINE),
        _ => RegKey::predef(HKEY_CURRENT_USER),
    };
    match val {
        Some(v) => {
            let (key, _) = root.create_subkey(path).map_err(|e| format!("{path}: {e}"))?;
            match kind {
                "dword" => key.set_value(name, &(v.as_u64().unwrap_or(0) as u32)),
                _ => key.set_value(name, &v.as_str().unwrap_or("").to_string()),
            }
            .map_err(|e| format!("{path}\\{name}: {e}"))
        }
        None => {
            if let Ok(key) = root.open_subkey_with_flags(path, KEY_SET_VALUE) {
                let _ = key.delete_value(name);
            }
            Ok(())
        }
    }
}
