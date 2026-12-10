//! Replays real scroll-wheel captures (`tools/da2ctl.py wheel-log`) through
//! the detent decoder at the firmware's 250 µs sample rate.
//!
//! * `wheel-down-slow.csv`, `wheel-up-slow.csv`: one detent per segment,
//!   scrolled slowly in one direction for about four turns.
//! * `wheel-fast.csv`: one fast flick per segment, both directions.

use da2_logic::detent::{DetentDecoder, WheelConfig};

const SAMPLE_US: u32 = 250;
const DEBOUNCE: u8 = 3;
const REST_SAMPLES: u16 = 600; // 150 ms
/// Segments it may take to learn the shifted detents: the first pass of each
/// is missed and its step arrives with the next bump (24 detents per turn).
const WARMUP: usize = 25;

struct Event {
    segment: usize,
    t_us: u32,
    state: u8,
}

fn load(csv: &str) -> Vec<Event> {
    csv.lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            Event {
                segment: f[0].parse().unwrap(),
                t_us: f[2].parse().unwrap(),
                state: (f[4].parse::<u8>().unwrap() << 1) | f[5].parse::<u8>().unwrap(),
            }
        })
        .collect()
}

/// Steps sent per segment, plus net raw transitions per segment.
fn replay(csv: &str) -> Vec<(usize, i32)> {
    let ev = load(csv);
    let s0 = ev[0].state;
    let mut d = DetentDecoder::new(
        s0 & 2 != 0,
        s0 & 1 != 0,
        WheelConfig::default(),
        DEBOUNCE,
        REST_SAMPLES,
    );
    let mut out: Vec<(usize, i32)> = vec![];
    for (i, e) in ev.iter().enumerate().skip(1) {
        // Samples from this event until the next one (or a long rest).
        let samples = match ev.get(i + 1) {
            Some(n) => (n.t_us.wrapping_sub(e.t_us) / SAMPLE_US).clamp(1, 8000),
            None => 8000,
        };
        let mut steps = 0;
        for _ in 0..samples {
            steps += d.update(e.state & 2 != 0, e.state & 1 != 0) as i32;
        }
        match out.last_mut() {
            Some((seg, total)) if *seg == e.segment => *total += steps,
            _ => out.push((e.segment, steps)),
        }
    }
    out
}

fn check_slow(csv: &str, dir: i32) {
    let seg = replay(csv);
    let bad: Vec<_> = seg
        .iter()
        .filter(|&&(n, s)| n > WARMUP && s != dir)
        .collect();
    let warm_bad: Vec<_> = seg
        .iter()
        .filter(|&&(n, s)| n > 1 && n <= WARMUP && s != dir)
        .collect();
    println!("warm-up deviations: {warm_bad:?}");
    assert!(bad.is_empty(), "segments without exactly one step: {bad:?}");
    let total: i32 = seg.iter().map(|s| s.1).sum();
    let warm_total: i32 = seg.iter().filter(|s| s.0 > 1).map(|s| s.1).sum();
    println!("total {total}, from segment 2 {warm_total}");
}

#[test]
fn slow_down_one_step_per_detent() {
    check_slow(include_str!("data/wheel-down-slow.csv"), -1);
}

#[test]
fn slow_up_one_step_per_detent() {
    check_slow(include_str!("data/wheel-up-slow.csv"), 1);
}

#[test]
fn fast_flicks_count_whole_detents() {
    // Each flick moves a whole number of detents: compare with the raw
    // transition count / 2.
    let csv = include_str!("data/wheel-fast.csv");
    let ev = load(csv);
    let table = |a: u8, b: u8| -> i32 {
        match (a, b) {
            (0, 1) | (1, 3) | (3, 2) | (2, 0) => 1,
            (1, 0) | (3, 1) | (2, 3) | (0, 2) => -1,
            _ => 0,
        }
    };
    let mut raw = std::collections::BTreeMap::<usize, i32>::new();
    for w in ev.windows(2) {
        *raw.entry(w[1].segment).or_default() += table(w[0].state, w[1].state);
    }
    for (n, steps) in replay(csv) {
        let expect = -raw[&n] as f32 / 2.0;
        println!("flick {n:2}: steps {steps:+3}, raw/2 {expect:+5.1}");
        assert!(
            (steps as f32 - expect).abs() <= 1.0,
            "flick {n}: {steps} steps for {expect} detents"
        );
    }
}
