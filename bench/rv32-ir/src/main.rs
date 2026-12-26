//! Exact instruction rows for `Backoff`, on rv32imac.
//!
//! Two corpora. The common case is a connect loop: the coreMQTT-shaped
//! contexts, a few attempts, then the refusal. The other shape is everything
//! that is not that: a reconnect loop that never gives up and so lives on the
//! clamp, a climb over the whole `u16` range, the edge contexts, and callers
//! that keep asking after exhaustion.
//!
//! Every input goes through `black_box`, and every delay, verdict and the
//! context's own state fold into the anchor.
#![no_std]
#![no_main]
use panic_halt as _;
use riscv as _;
mod rig;
use core::hint::black_box;
use rig::{fold, pass, row};
use rusty_rtos_backoff_core::{Backoff, RETRY_FOREVER};

const SEED: u64 = 0xcbf2_9ce4_8422_2325;
const REPS: u32 = if cfg!(feature = "tiny") { 4 } else { 200 };

/// The shapes a network client configures.
static COMMON: [(u16, u16, u32); 4] = [
    (500, 5_000, 5),
    (500, 10_000, 5),
    (1_000, 10_000, 3),
    (250, 32_000, 8),
];

/// Base equal to, above and next to the ceiling; zero; odd; one and no attempts.
static EDGES: [(u16, u16, u32); 8] = [
    (0, 0, 3),
    (0, 1_000, 6),
    (1, 1, 8),
    (1_000, 100, 6),
    (499, 999, 4),
    (u16::MAX, u16::MAX, 2),
    (100, 999, 1),
    (250, 4_000, 0),
];

/// Random values, with the modulo's edges among them. Chosen, not generated:
/// a generator would be measured along with the thing under test.
static RANDOM: [u32; 8] = [
    0,
    1,
    0x7FFF_FFFF,
    u32::MAX,
    12_345,
    0xDEAD_BEEF,
    65_535,
    65_536,
];

/// The context's whole state, so a wrong climb moves the anchor too.
#[inline(always)]
fn state(h: u64, b: &Backoff) -> u64 {
    fold(
        fold(h, u64::from(b.next_jitter_max())),
        u64::from(b.attempts_done()),
    )
}

/// Drive each context until it is refused: the retry loop as written.
#[inline(always)]
fn drain(table: &[(u16, u16, u32)]) -> u64 {
    let mut h = SEED;
    for r in 0..REPS {
        for &(base, max, attempts) in black_box(table) {
            let mut b = Backoff::new(base, max, attempts);
            let mut i = r as usize;
            while let Ok(delay) = b.next_backoff(black_box(RANDOM[i % 8])) {
                h = fold(h, u64::from(delay));
                i += 1;
            }
            h = state(h, &b);
        }
    }
    h
}

/// `calls` draws from one context that is held in memory between them.
#[inline(always)]
fn steady(base: u16, max: u16, attempts: u32, calls: u32) -> u64 {
    let mut h = SEED;
    let mut b = black_box(Backoff::new(base, max, attempts));
    for i in 0..calls {
        let b = black_box(&mut b);
        h = match b.next_backoff(black_box(RANDOM[i as usize % 8])) {
            Ok(delay) => fold(h, u64::from(delay)),
            Err(_) => fold(h, 0x1_0000),
        };
    }
    state(h, &b)
}

/// One attempt behind a call, as a driver that keeps its context in a struct
/// makes it, and forwards the answer with `?`.
#[inline(never)]
fn one_attempt(b: &mut Backoff, random: u32) -> rusty_rtos_core::error::Result<u16> {
    b.next_backoff(random)
}

#[riscv_rt::entry]
fn main() -> ! {
    row("connect_common", || drain(&COMMON));
    row("connect_edges", || drain(&EDGES));
    row("climb_full", || {
        let mut h = SEED;
        for _ in 0..REPS {
            h = fold(h, steady(1, u16::MAX, 20, 17));
        }
        h
    });
    row("forever_clamped", || {
        steady(250, 4_000, RETRY_FOREVER, 8 * REPS)
    });
    row("refused", || steady(250, 4_000, 0, 8 * REPS));
    row("driver_call", || {
        let mut h = SEED;
        let mut b = black_box(Backoff::new(500, 10_000, 8 * REPS - 20));
        for i in 0..8 * REPS {
            h = match one_attempt(&mut b, RANDOM[i as usize % 8]) {
                Ok(delay) => fold(h, u64::from(delay)),
                Err(_) => fold(h, 0x1_0000),
            };
        }
        state(h, &b)
    });
    row("ask_first", || {
        // `exhausted()` before each draw, the other way to write the loop.
        let mut h = SEED;
        for r in 0..REPS {
            for &(base, max, attempts) in black_box(&COMMON) {
                let mut b = Backoff::new(base, max, attempts);
                let mut i = r as usize;
                while !b.exhausted() {
                    if let Ok(delay) = b.next_backoff(black_box(RANDOM[i % 8])) {
                        h = fold(h, u64::from(delay));
                    }
                    i += 1;
                }
                h = state(h, &b);
            }
        }
        h
    });
    pass()
}
