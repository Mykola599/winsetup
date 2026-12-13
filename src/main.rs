#![windows_subsystem = "windows"]

#[cfg(not(windows))]
compile_error!("WinSetup changes the Windows registry, Appx packages and uses winget, so it builds only for Windows.");

mod actions;
mod app;
mod data;
mod disks;
mod download;
mod i18n;
mod icons;
mod install;
mod office;
mod perf;
mod search;
mod settings;
mod shared;
mod sys;
mod system;
mod theme;
mod tweaks;
mod ui;

fn main() -> eframe::Result<()> {
    let st = settings::Settings::load();
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions {
        vsync: st.vsync,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("WinSetup")
            .with_inner_size([1150.0, 740.0])
            .with_min_inner_size([820.0, 520.0]),
        ..Default::default()
    };
    #[cfg(feature = "wgpu")]
    if st.use_wgpu {
        options.renderer = eframe::Renderer::Wgpu;
    }
    eframe::run_native(
        "WinSetup",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
