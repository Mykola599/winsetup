//! State shared between the UI thread and background jobs.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

#[derive(Default)]
pub struct Shared {
    pub log: Mutex<Vec<String>>,
    pub busy: AtomicBool,
    pub ru: AtomicBool,
    pub dl_done: AtomicU64,
    pub dl_total: AtomicU64,
}

impl Shared {
    pub fn log(&self, s: impl Into<String>) {
        if let Ok(mut l) = self.log.lock() {
            l.push(s.into());
            if l.len() > 2000 {
                l.drain(0..500);
            }
        }
    }
    /// Log text in the current UI language.
    pub fn t(&self, en: &'static str, ru: &'static str) -> &'static str {
        if self.ru.load(Ordering::Relaxed) { ru } else { en }
    }
    pub fn is_busy(&self) -> bool {
        self.busy.load(Ordering::Relaxed)
    }
}
