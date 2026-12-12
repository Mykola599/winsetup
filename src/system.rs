//! "My PC" tab: system info, quick Windows tools, maintenance actions.
use crate::shared::Shared;
use crate::sys;
use serde::Deserialize;

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct SysInfo {
    #[serde(rename = "OS")]
    pub os: String,
    #[serde(rename = "Build")]
    pub build: String,
    #[serde(rename = "Arch")]
    pub arch: String,
    #[serde(rename = "Cpu")]
    pub cpu: String,
    #[serde(rename = "Cores")]
    pub cores: u32,
    #[serde(rename = "Threads")]
    pub threads: u32,
    #[serde(rename = "RamGB")]
    pub ram_gb: f64,
    #[serde(rename = "Gpu")]
    pub gpu: String,
    #[serde(rename = "Board")]
    pub board: String,
    #[serde(rename = "Uptime")]
    pub uptime_h: u32,
}

#[derive(Default)]
pub struct SysState {
    pub requested: bool,
    pub loading: bool,
    pub info: Option<SysInfo>,
}

pub fn fetch_info() -> Option<SysInfo> {
    let script = "$os=Get-CimInstance Win32_OperatingSystem; \
        $cpu=Get-CimInstance Win32_Processor | Select-Object -First 1; \
        $gpu=Get-CimInstance Win32_VideoController; \
        $cs=Get-CimInstance Win32_ComputerSystem; \
        $bb=Get-CimInstance Win32_BaseBoard; \
        [pscustomobject]@{ OS=$os.Caption; Build=[string]$os.BuildNumber; Arch=$os.OSArchitecture; \
          Cpu=$cpu.Name.Trim(); Cores=[int]$cpu.NumberOfCores; Threads=[int]$cpu.NumberOfLogicalProcessors; \
          RamGB=[math]::Round($cs.TotalPhysicalMemory/1GB,1); Gpu=(($gpu | ForEach-Object { $_.Name }) -join ', '); \
          Board=($bb.Manufacturer + ' ' + $bb.Product); \
          Uptime=[int]((Get-Date) - $os.LastBootUpTime).TotalHours } | ConvertTo-Json -Compress";
    let out = sys::ps(script).ok()?;
    serde_json::from_str(out.trim()).ok()
}

pub struct Tool {
    pub en: &'static str,
    pub ru: &'static str,
    pub target: &'static str,
}

pub const TOOLS: &[Tool] = &[
    Tool { en: "Device Manager", ru: "Диспетчер устройств", target: "devmgmt.msc" },
    Tool { en: "Disk Management", ru: "Управление дисками", target: "diskmgmt.msc" },
    Tool { en: "Task Manager", ru: "Диспетчер задач", target: "taskmgr" },
    Tool { en: "Services", ru: "Службы", target: "services.msc" },
    Tool { en: "Installed programs", ru: "Установленные программы", target: "appwiz.cpl" },
    Tool { en: "Startup apps", ru: "Автозагрузка", target: "ms-settings:startupapps" },
    Tool { en: "Windows Update", ru: "Центр обновления", target: "ms-settings:windowsupdate" },
    Tool { en: "Network connections", ru: "Сетевые подключения", target: "ncpa.cpl" },
    Tool { en: "Environment variables", ru: "Переменные среды", target: "sysdm.cpl" },
    Tool { en: "Power options", ru: "Электропитание", target: "powercfg.cpl" },
    Tool { en: "Display settings", ru: "Настройки экрана", target: "ms-settings:display" },
    Tool { en: "Sound settings", ru: "Настройки звука", target: "mmsys.cpl" },
    Tool { en: "Resource Monitor", ru: "Монитор ресурсов", target: "resmon" },
    Tool { en: "Event Viewer", ru: "Просмотр событий", target: "eventvwr.msc" },
    Tool { en: "Registry Editor", ru: "Редактор реестра", target: "regedit" },
    Tool { en: "DirectX diagnostics", ru: "Диагностика DirectX", target: "dxdiag" },
    Tool { en: "Disk Cleanup", ru: "Очистка диска", target: "cleanmgr" },
    Tool { en: "Windows version", ru: "Версия Windows", target: "winver" },
];

pub fn open_tool(target: &str) {
    let _ = sys::hidden("cmd").args(["/c", "start", "", target]).spawn();
}

pub struct Maint {
    pub en: &'static str,
    pub ru: &'static str,
    pub desc_en: &'static str,
    pub desc_ru: &'static str,
    pub script: &'static str,
}

pub const MAINT: &[Maint] = &[
    Maint { en: "Flush DNS cache", ru: "Сбросить кеш DNS",
        desc_en: "Fixes sites that do not open after DNS changes", desc_ru: "Помогает, когда сайты не открываются после смены DNS",
        script: "ipconfig /flushdns" },
    Maint { en: "Reset network stack", ru: "Сбросить сетевой стек",
        desc_en: "Winsock and IP reset (reboot needed)", desc_ru: "Сброс Winsock и IP (нужна перезагрузка)",
        script: "netsh winsock reset; netsh int ip reset; ipconfig /flushdns" },
    Maint { en: "Check system files (SFC)", ru: "Проверить системные файлы (SFC)",
        desc_en: "Scans and repairs Windows files. Takes several minutes", desc_ru: "Проверяет и чинит файлы Windows. Занимает несколько минут",
        script: "sfc /scannow" },
    Maint { en: "Repair Windows image (DISM)", ru: "Восстановить образ Windows (DISM)",
        desc_en: "Repairs the component store. Takes 10-30 minutes", desc_ru: "Чинит хранилище компонентов. Занимает 10-30 минут",
        script: "DISM /Online /Cleanup-Image /RestoreHealth" },
    Maint { en: "Check system disk (read-only)", ru: "Проверить системный диск (без изменений)",
        desc_en: "chkdsk in read-only mode", desc_ru: "chkdsk в режиме только чтения",
        script: "chkdsk $env:SystemDrive" },
    Maint { en: "Empty Recycle Bin", ru: "Очистить корзину",
        desc_en: "Deletes everything in the Recycle Bin", desc_ru: "Удаляет всё из корзины",
        script: "Clear-RecycleBin -Force -ErrorAction SilentlyContinue" },
    Maint { en: "Clean temporary files", ru: "Удалить временные файлы",
        desc_en: "Clears user and Windows temp folders", desc_ru: "Чистит временные папки пользователя и Windows",
        script: "Remove-Item \"$env:TEMP\\*\" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item \"$env:SystemRoot\\Temp\\*\" -Recurse -Force -ErrorAction SilentlyContinue" },
    Maint { en: "Restart Explorer", ru: "Перезапустить Проводник",
        desc_en: "Fixes a frozen taskbar or desktop", desc_ru: "Помогает, если завис рабочий стол или панель задач",
        script: "Stop-Process -Name explorer -Force" },
];

pub fn run_maint(m: &Maint, sh: &Shared) {
    let ru = sh.ru.load(std::sync::atomic::Ordering::Relaxed);
    sh.log(format!("== {}", if ru { m.ru } else { m.en }));
    match sys::ps(m.script) {
        Ok(o) => {
            let clean: String = o.chars().filter(|c| *c != '\0').collect();
            let lines: Vec<&str> = clean.lines().filter(|l| !l.trim().is_empty()).collect();
            let from = lines.len().saturating_sub(12);
            for l in &lines[from..] {
                sh.log(format!("  {l}"));
            }
            sh.log(sh.t("  done", "  готово"));
        }
        Err(e) => sh.log(format!("  error: {e}")),
    }
}
