//! Disk / volume management through PowerShell Storage cmdlets.
use crate::shared::Shared;
use crate::sys;
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct RawPart {
    #[serde(default)]
    disk_number: u32,
    #[serde(default)]
    partition_number: u32,
    #[serde(default)]
    drive_letter: Option<String>,
    #[serde(default, rename = "SizeGB")]
    size_gb: f64,
    #[serde(default, rename = "Type")]
    kind: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
struct RawVol {
    #[serde(default)]
    drive_letter: Option<String>,
    #[serde(default)]
    file_system_label: Option<String>,
    #[serde(default)]
    file_system: Option<String>,
    #[serde(default, rename = "FreeGB")]
    free_gb: f64,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Disk {
    #[serde(default)]
    pub number: u32,
    #[serde(default)]
    pub friendly_name: String,
    #[serde(default, rename = "SizeGB")]
    pub size_gb: f64,
    #[serde(default)]
    pub style: String,
}

#[derive(Clone, Default)]
pub struct Part {
    pub disk: u32,
    pub number: u32,
    pub letter: Option<char>,
    pub size_gb: f64,
    pub free_gb: f64,
    pub kind: String,
    pub label: String,
    pub fs: String,
}

fn as_list<T: for<'de> Deserialize<'de>>(json: &str) -> Vec<T> {
    let t = json.trim();
    if t.is_empty() {
        return vec![];
    }
    if t.starts_with('[') {
        serde_json::from_str(t).unwrap_or_default()
    } else {
        serde_json::from_str::<T>(t).map(|x| vec![x]).unwrap_or_default()
    }
}

fn letter(s: &Option<String>) -> Option<char> {
    s.as_ref().and_then(|s| s.chars().next()).filter(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase())
}

pub fn list() -> (Vec<Disk>, Vec<Part>) {
    let disks = sys::ps(
        "Get-Disk | Select-Object Number,FriendlyName,@{n='Style';e={[string]$_.PartitionStyle}},@{n='SizeGB';e={[math]::Round($_.Size/1GB,1)}} | ConvertTo-Json -Compress",
    )
    .map(|s| as_list::<Disk>(&s))
    .unwrap_or_default();
    let raw = sys::ps(
        "Get-Partition | Select-Object DiskNumber,PartitionNumber,@{n='DriveLetter';e={if($_.DriveLetter){[string]$_.DriveLetter}else{$null}}},@{n='Type';e={[string]$_.Type}},@{n='SizeGB';e={[math]::Round($_.Size/1GB,2)}} | ConvertTo-Json -Compress",
    )
    .map(|s| as_list::<RawPart>(&s))
    .unwrap_or_default();
    let vols = sys::ps(
        "Get-Volume | Where-Object DriveLetter | Select-Object @{n='DriveLetter';e={[string]$_.DriveLetter}},FileSystemLabel,FileSystem,@{n='FreeGB';e={[math]::Round($_.SizeRemaining/1GB,2)}} | ConvertTo-Json -Compress",
    )
    .map(|s| as_list::<RawVol>(&s))
    .unwrap_or_default();

    let parts = raw
        .into_iter()
        .map(|r| {
            let l = letter(&r.drive_letter);
            let v = l.and_then(|l| vols.iter().find(|v| letter(&v.drive_letter) == Some(l)));
            Part {
                disk: r.disk_number,
                number: r.partition_number,
                letter: l,
                size_gb: r.size_gb,
                free_gb: v.map(|v| v.free_gb).unwrap_or(0.0),
                kind: r.kind,
                label: v.and_then(|v| v.file_system_label.clone()).unwrap_or_default(),
                fs: v.and_then(|v| v.file_system.clone()).unwrap_or_default(),
            }
        })
        .collect();
    (disks, parts)
}

fn run(sh: &Shared, title: String, script: String) {
    sh.log(format!("== {title}"));
    match sys::ps(&script) {
        Ok(o) => {
            if !o.trim().is_empty() {
                sh.log(o.trim().to_string());
            }
            sh.log(sh.t("  ok", "  готово"));
        }
        Err(e) => sh.log(format!("  error: {e}")),
    }
}

pub fn shrink(letter: char, gb: f64, sh: &Shared) {
    run(sh, format!("{letter}: -{gb} GB"), format!(
        "$p=Get-Partition -DriveLetter {letter}; Resize-Partition -DriveLetter {letter} -Size ($p.Size - {gb}GB)"));
}

pub fn extend_max(letter: char, sh: &Shared) {
    run(sh, format!("{letter}: -> max"), format!(
        "$m=(Get-PartitionSupportedSize -DriveLetter {letter}).SizeMax; Resize-Partition -DriveLetter {letter} -Size $m"));
}

/// Creates a new NTFS volume in the free space of a disk.
pub fn create_volume(disk: u32, gb: Option<f64>, label: &str, sh: &Shared) {
    let label: String = label.chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '_').collect();
    let size = match gb {
        Some(g) => format!("-Size {g}GB"),
        None => "-UseMaximumSize".to_string(),
    };
    run(sh, format!("disk {disk}: new volume"), format!(
        "New-Partition -DiskNumber {disk} {size} -AssignDriveLetter | Format-Volume -FileSystem NTFS -NewFileSystemLabel '{label}' -Confirm:$false"));
}

/// DESTRUCTIVE: deletes a volume (to merge: delete it, then extend the neighbour).
pub fn delete_volume(letter: char, sh: &Shared) {
    run(sh, format!("delete {letter}:"), format!("Remove-Partition -DriveLetter {letter} -Confirm:$false"));
}

pub fn change_letter(old: char, new: char, sh: &Shared) {
    run(sh, format!("{old}: -> {new}:"), format!("Set-Partition -DriveLetter {old} -NewDriveLetter {new}"));
}
