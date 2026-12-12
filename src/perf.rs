//! Tiny self-monitor (CPU / RAM of this process) and thread priority helper.
//! Uses kernel32 directly, no extra crates.
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct FileTime {
    lo: u32,
    hi: u32,
}
impl FileTime {
    fn as_u64(self) -> u64 {
        ((self.hi as u64) << 32) | self.lo as u64
    }
}

#[repr(C)]
#[derive(Default)]
struct Pmc {
    cb: u32,
    page_faults: u32,
    peak_ws: usize,
    ws: usize,
    q1: usize,
    q2: usize,
    q3: usize,
    q4: usize,
    pagefile: usize,
    peak_pagefile: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn GetProcessTimes(h: isize, c: *mut FileTime, e: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32;
    fn K32GetProcessMemoryInfo(h: isize, p: *mut Pmc, cb: u32) -> i32;
    fn GetCurrentThread() -> isize;
    fn SetThreadPriority(h: isize, p: i32) -> i32;
}

/// Background threads call this so they never compete with the UI or with games.
pub fn lower_thread_priority() {
    // THREAD_PRIORITY_BELOW_NORMAL = -1
    unsafe {
        SetThreadPriority(GetCurrentThread(), -1);
    }
}

fn cpu_time_100ns() -> u64 {
    let mut c = FileTime::default();
    let mut e = FileTime::default();
    let mut k = FileTime::default();
    let mut u = FileTime::default();
    unsafe {
        GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u);
    }
    k.as_u64() + u.as_u64()
}

fn working_set_mb() -> f32 {
    let mut m = Pmc::default();
    m.cb = std::mem::size_of::<Pmc>() as u32;
    unsafe {
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, m.cb);
    }
    m.ws as f32 / (1024.0 * 1024.0)
}

pub struct Sampler {
    last_cpu: u64,
    last_at: Instant,
    cores: f32,
    pub cpu_pct: f32,
    pub mem_mb: f32,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            last_cpu: cpu_time_100ns(),
            last_at: Instant::now(),
            cores: std::thread::available_parallelism().map(|n| n.get() as f32).unwrap_or(1.0),
            cpu_pct: 0.0,
            mem_mb: working_set_mb(),
        }
    }

    /// Call as often as you like; it samples at most every 2 seconds.
    pub fn tick(&mut self) {
        let dt = self.last_at.elapsed();
        if dt < Duration::from_secs(2) {
            return;
        }
        let now = cpu_time_100ns();
        let used = (now.saturating_sub(self.last_cpu)) as f32 / 1e7;
        self.cpu_pct = (used / (dt.as_secs_f32() * self.cores) * 100.0).clamp(0.0, 100.0);
        self.mem_mb = working_set_mb();
        self.last_cpu = now;
        self.last_at = Instant::now();
    }
}
