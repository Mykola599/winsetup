//! App icons: `icons\<id>.png` next to the exe wins, otherwise a cached icon
//! (downloaded once in the background into %APPDATA%\WinSetup\icons_v2).
//! Every downloaded icon is resampled with Lanczos to a clean 72x72 PNG, so cards stay sharp.
use crate::data::{exe_dir, AppEntry};
use crate::perf;
use crate::settings::app_data_dir;
use image::{imageops, ImageFormat, Rgba, RgbaImage};
use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SIZE: u32 = 72;

pub fn cache_dir() -> PathBuf {
    app_data_dir().join("icons_v2")
}

pub fn scan() -> HashMap<String, PathBuf> {
    let mut map = HashMap::new();
    for dir in [cache_dir(), exe_dir().join("icons")] {
        // later dirs override earlier ones: user-provided icons win
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) == Some("png") {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        map.insert(stem.to_string(), p);
                    }
                }
            }
        }
    }
    map
}

/// Decode, fit into a SIZE x SIZE transparent square (keeping aspect), re-encode as PNG.
fn normalize(bytes: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    if w < 8 || h < 8 {
        return None;
    }
    let k = SIZE as f32 / w.max(h) as f32;
    let nw = ((w as f32 * k).round() as u32).clamp(1, SIZE);
    let nh = ((h as f32 * k).round() as u32).clamp(1, SIZE);
    let resized = imageops::resize(&img, nw, nh, imageops::FilterType::Lanczos3);
    let mut canvas = RgbaImage::from_pixel(SIZE, SIZE, Rgba([0, 0, 0, 0]));
    imageops::overlay(&mut canvas, &resized, ((SIZE - nw) / 2) as i64, ((SIZE - nh) / 2) as i64);
    let mut out = Cursor::new(Vec::new());
    canvas.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// Starts background workers that fetch missing icons. `pending` counts jobs left.
pub fn spawn_download(apps: &[AppEntry], pending: Arc<AtomicUsize>) {
    let have = scan();
    let todo: Vec<(String, String)> = apps
        .iter()
        .filter(|a| !have.contains_key(&a.id))
        .filter_map(|a| {
            let url = match (&a.icon, a.site.is_empty()) {
                (Some(u), _) => u.clone(),
                (None, false) => format!("https://www.google.com/s2/favicons?domain={}&sz=256", a.site),
                (None, true) => return None,
            };
            Some((a.id.clone(), url))
        })
        .collect();
    if todo.is_empty() {
        return;
    }
    let _ = std::fs::create_dir_all(cache_dir());
    pending.store(todo.len(), Ordering::SeqCst);
    let queue = Arc::new(Mutex::new(todo));
    for _ in 0..3 {
        let q = queue.clone();
        let pending = pending.clone();
        std::thread::spawn(move || {
            perf::lower_thread_priority();
            let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(10)).build();
            loop {
                let job = q.lock().ok().and_then(|mut v| v.pop());
                let Some((id, url)) = job else { break };
                if let Ok(resp) = agent.get(&url).call() {
                    let mut buf = Vec::new();
                    if resp.into_reader().take(3_000_000).read_to_end(&mut buf).is_ok() {
                        if let Some(png) = normalize(&buf) {
                            let _ = std::fs::write(cache_dir().join(format!("{id}.png")), png);
                        }
                    }
                }
                pending.fetch_sub(1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(40));
            }
        });
    }
}
