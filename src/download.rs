//! Multi-connection downloader (HTTP Range) with a single-stream fallback.
use crate::shared::Shared;
use std::fs::File;
use std::io::Read;
use std::os::windows::fs::FileExt;
use std::path::Path;
use std::sync::atomic::Ordering;

const MIN_PARALLEL: u64 = 4 * 1024 * 1024;

pub fn fetch(url: &str, dest: &Path, threads: usize, sh: &Shared) -> Result<(), String> {
    if let Some(d) = dest.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    sh.dl_done.store(0, Ordering::Relaxed);
    sh.dl_total.store(0, Ordering::Relaxed);

    let (len, ranges) = match ureq::head(url).call() {
        Ok(r) => (
            r.header("content-length").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0),
            r.header("accept-ranges").map(|v| v.contains("bytes")).unwrap_or(false),
        ),
        Err(_) => (0, false),
    };
    sh.dl_total.store(len, Ordering::Relaxed);

    if len >= MIN_PARALLEL && ranges && threads > 1 {
        parallel(url, dest, len, threads, sh)
    } else {
        single(url, dest, sh)
    }
}

fn single(url: &str, dest: &Path, sh: &Shared) -> Result<(), String> {
    let resp = ureq::get(url).call().map_err(|e| e.to_string())?;
    if let Some(l) = resp.header("content-length").and_then(|v| v.parse::<u64>().ok()) {
        sh.dl_total.store(l, Ordering::Relaxed);
    }
    let mut reader = resp.into_reader();
    let file = File::create(dest).map_err(|e| e.to_string())?;
    let mut off = 0u64;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.seek_write(&buf[..n], off).map_err(|e| e.to_string())?;
        off += n as u64;
        sh.dl_done.fetch_add(n as u64, Ordering::Relaxed);
    }
    Ok(())
}

fn parallel(url: &str, dest: &Path, len: u64, threads: usize, sh: &Shared) -> Result<(), String> {
    let file = File::create(dest).map_err(|e| e.to_string())?;
    file.set_len(len).map_err(|e| e.to_string())?;
    let chunk = (len + threads as u64 - 1) / threads as u64;

    let results: Vec<Result<(), String>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads as u64)
            .filter(|i| i * chunk < len)
            .map(|i| {
                let file = &file;
                s.spawn(move || -> Result<(), String> {
                    let start = i * chunk;
                    let end = ((i + 1) * chunk).min(len) - 1;
                    let resp = ureq::get(url)
                        .set("Range", &format!("bytes={start}-{end}"))
                        .call()
                        .map_err(|e| e.to_string())?;
                    let mut reader = resp.into_reader();
                    let mut buf = vec![0u8; 256 * 1024];
                    let mut off = start;
                    loop {
                        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
                        if n == 0 {
                            break;
                        }
                        file.seek_write(&buf[..n], off).map_err(|e| e.to_string())?;
                        off += n as u64;
                        sh.dl_done.fetch_add(n as u64, Ordering::Relaxed);
                    }
                    if off != end + 1 {
                        return Err("incomplete chunk".into());
                    }
                    Ok(())
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or(Err("thread panic".into()))).collect()
    });

    results.into_iter().collect::<Result<Vec<_>, _>>().map(|_| ())
}
