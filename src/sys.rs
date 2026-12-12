//! Small helpers to run hidden processes / PowerShell.
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;

pub fn hidden(program: &str) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(CREATE_NO_WINDOW).stdin(Stdio::null());
    c
}

/// Like `hidden`, but the child runs at below-normal priority so the PC stays responsive
/// while installers work (children inherit the priority).
pub fn hidden_low(program: &str) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS).stdin(Stdio::null());
    c
}

/// Runs a PowerShell snippet, returns Ok(stdout) or Err(stderr/exit info).
pub fn ps(script: &str) -> Result<String, String> {
    // force UTF-8 output, otherwise Cyrillic text comes back in the OEM code page
    let full = format!("try {{ [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 }} catch {{}}; {script}");
    let out = hidden("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &full])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() { format!("exit code {:?}", out.status.code()) } else { err })
    }
}
