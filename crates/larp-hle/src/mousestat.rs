//! Mouse-look pacing diagnostics (`LARP_MOUSE_STATS`, on unless `0`).
//!
//! Records when raw mouse packets arrive (`raw_input`) and when the title's
//! look takes the counts gathered since (`take_delta`), and every five
//! seconds with motion logs how even that was: the gaps between packets
//! (a pump batching them shows near-zero gaps and frame-long ones), the
//! gaps between takes, takes that found nothing while the mouse moved
//! (a stall) and takes far above their neighbours (a double), and whether
//! packets and takes run on the same thread.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const WINDOW_US: u64 = 5_000_000;
const PACKETS_KEPT: usize = 20_000;
const TAKES_KEPT: usize = 2_000;
/// A take whose neighbours both moved, within this of it, while it got
/// nothing is a stall.
const MOVING_NEAR_US: u64 = 60_000;

#[derive(Clone, Copy)]
struct Take {
    at: u64,
    counts: u32,
    packets: u32,
    since_packet: u64,
    thread: u32,
}

struct Stats {
    start: u64,
    packet_at: Vec<u64>,
    packet_thread: u32,
    threads_differ: u32,
    packets_since_take: u32,
    last_packet: u64,
    takes: Vec<Take>,
    raw_thread: bool,
}

static STATS: Mutex<Stats> = Mutex::new(Stats {
    start: 0,
    packet_at: Vec::new(),
    packet_thread: 0,
    threads_differ: 0,
    packets_since_take: 0,
    last_packet: 0,
    takes: Vec::new(),
    raw_thread: false,
});

fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static SAID: AtomicBool = AtomicBool::new(false);
    let on = *ON.get_or_init(|| std::env::var("LARP_MOUSE_STATS").map_or(true, |v| v.trim() != "0"));
    if on && !SAID.swap(true, Ordering::Relaxed) {
        tracing::info!("mouse pacing: diagnostics on, a line every 5 s with motion (LARP_MOUSE_STATS=0 turns them off)");
    }
    on
}

fn thread_id() -> u32 {
    // SAFETY: a plain query.
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }
}

/// A raw mouse packet with relative motion arrived, at `now` (µs).
pub(crate) fn packet(now: u64, raw_thread: bool) {
    if !enabled() {
        return;
    }
    let mut s = STATS.lock().unwrap_or_else(|e| e.into_inner());
    if s.packet_at.len() < PACKETS_KEPT {
        s.packet_at.push(now);
    }
    s.packet_thread = thread_id();
    s.packets_since_take += 1;
    s.last_packet = now;
    s.raw_thread = raw_thread;
}

/// The look took `(dx, dy)` at `now` (µs): a fresh drain, not a shared latch.
pub(crate) fn take(now: u64, dx: i32, dy: i32) {
    if !enabled() {
        return;
    }
    let mut s = STATS.lock().unwrap_or_else(|e| e.into_inner());
    if s.start == 0 {
        s.start = now;
    }
    let thread = thread_id();
    if s.packets_since_take > 0 && s.packet_thread != thread {
        s.threads_differ += 1;
    }
    let t = Take {
        at: now,
        counts: dx.unsigned_abs().saturating_add(dy.unsigned_abs()),
        packets: s.packets_since_take,
        since_packet: if s.last_packet == 0 { u64::MAX } else { now.saturating_sub(s.last_packet) },
        thread,
    };
    s.packets_since_take = 0;
    if s.takes.len() < TAKES_KEPT {
        s.takes.push(t);
    }
    if now.saturating_sub(s.start) >= WINDOW_US {
        report(&s);
        let raw_thread = s.raw_thread;
        *s = Stats { start: now, raw_thread, ..take_empty() };
    }
}

fn take_empty() -> Stats {
    Stats {
        start: 0,
        packet_at: Vec::new(),
        packet_thread: 0,
        threads_differ: 0,
        packets_since_take: 0,
        last_packet: 0,
        takes: Vec::new(),
        raw_thread: false,
    }
}

fn pct(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn ms(us: u64) -> String {
    format!("{:.1}", us as f64 / 1000.0)
}

fn report(s: &Stats) {
    let takes = &s.takes;
    let moving = takes.iter().filter(|t| t.counts > 0).count();
    if moving < 10 {
        return;
    }
    // Gaps between packets, as the hook saw them arrive.
    let mut pgaps: Vec<u64> = s.packet_at.windows(2).map(|w| w[1].saturating_sub(w[0])).collect();
    pgaps.sort_unstable();
    let bunched = pgaps.iter().filter(|&&g| g < 200).count();
    // Gaps between takes.
    let mut tgaps: Vec<u64> = takes.windows(2).map(|w| w[1].at.saturating_sub(w[0].at)).collect();
    tgaps.sort_unstable();
    // Stalls: nothing taken while both neighbours moved, close by.
    // Doubles: at least 1.8 times both neighbours (all three moving).
    let (mut stalls, mut doubles, mut halves) = (0u32, 0u32, 0u32);
    for w in takes.windows(3) {
        let (a, b, c) = (w[0], w[1], w[2]);
        let near = b.at - a.at < MOVING_NEAR_US && c.at - b.at < MOVING_NEAR_US;
        if !near || a.counts == 0 || c.counts == 0 {
            continue;
        }
        if b.counts == 0 {
            stalls += 1;
        } else if f64::from(b.counts) >= 1.8 * f64::from(a.counts.max(c.counts)) {
            doubles += 1;
        } else if f64::from(b.counts) * 1.8 <= f64::from(a.counts.min(c.counts)) {
            halves += 1;
        }
    }
    // Speed jitter: counts per ms of each take against its neighbours' mean,
    // among runs of three moving takes (a steady hand gives a low figure).
    let mut jitter: Vec<u64> = Vec::new();
    for w in takes.windows(3) {
        if w.iter().any(|t| t.counts == 0) {
            continue;
        }
        let speed = |i: usize| f64::from(w[i].counts) / ((w[i].at - w[i - 1].at).max(1) as f64);
        let (b, c) = (speed(1), speed(2));
        let mean = (b + c) / 2.0;
        if mean > 0.0 {
            jitter.push(((b - c).abs() / mean * 100.0) as u64);
        }
    }
    jitter.sort_unstable();
    let mut packets: Vec<u64> = takes.iter().filter(|t| t.counts > 0).map(|t| u64::from(t.packets)).collect();
    packets.sort_unstable();
    let mut fresh: Vec<u64> = takes
        .iter()
        .filter(|t| t.counts > 0 && t.since_packet != u64::MAX)
        .map(|t| t.since_packet)
        .collect();
    fresh.sort_unstable();
    let threads: std::collections::BTreeSet<u32> = takes.iter().map(|t| t.thread).collect();
    let seq: Vec<String> = takes
        .iter()
        .skip_while(|t| t.counts == 0)
        .take(40)
        .map(|t| t.counts.to_string())
        .collect();
    tracing::info!(
        source = if s.raw_thread { "raw thread" } else { "game window pump" },
        takes = takes.len(),
        moving,
        take_gap_ms = format_args!("med {} p95 {} max {}", ms(pct(&tgaps, 0.5)), ms(pct(&tgaps, 0.95)), ms(pct(&tgaps, 1.0))),
        stalls,
        doubles,
        halves,
        speed_jitter_pct = format_args!("med {} p90 {}", pct(&jitter, 0.5), pct(&jitter, 0.9)),
        packets = s.packet_at.len(),
        packets_per_take = format_args!("med {} max {}", pct(&packets, 0.5), pct(&packets, 1.0)),
        packet_gap_ms = format_args!(
            "med {} p95 {} p99 {} max {}",
            ms(pct(&pgaps, 0.5)),
            ms(pct(&pgaps, 0.95)),
            ms(pct(&pgaps, 0.99)),
            ms(pct(&pgaps, 1.0))
        ),
        bunched_pct = (bunched * 100).checked_div(pgaps.len()).unwrap_or(0),
        last_packet_age_ms = format_args!("med {} p95 {}", ms(pct(&fresh, 0.5)), ms(pct(&fresh, 0.95))),
        take_threads = threads.len(),
        packet_on_other_thread = s.threads_differ,
        counts_seq = %seq.join(","),
        "mouse pacing: last 5 s"
    );
}
