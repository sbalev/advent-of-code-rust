//! Timing helper to compare two solutions of the same puzzle.
//!
//! Each day has an ignored `timing` test that calls [`compare`], and each year has an
//! ignored `timing_totals` test that calls [`print_total`]. Run them in release mode,
//! one at a time so they don't compete for the CPU:
//!
//! ```text
//! # one day
//! cargo test --release year2026::day07::tests::timing -- --ignored --nocapture
//! # all days of a year, followed by a line with the totals
//! cargo test --release year2026:: -- --ignored --nocapture --test-threads=1
//! ```
//!
//! The totals rely on libtest running tests in alphabetical order when `--test-threads=1`:
//! `year2026::tests::timing_totals` sorts after `year2026::dayNN::tests::timing`.
//! Its name has the same length as theirs, so that the lines printed after libtest's
//! `test <name> ... ` prefix stay aligned.

use std::hint::black_box;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Sums of the times measured by `compare` since the last `print_total`:
/// (mine, claude, number of days).
static TOTAL: Mutex<(Duration, Duration, u32)> = Mutex::new((Duration::ZERO, Duration::ZERO, 0));

/// Times `mine` and `claude` on `input` and prints one line with both times and the speedup.
/// Also checks that both give the same answer.
pub fn compare<R, M, C>(label: &str, input: &str, mine: M, claude: C)
where
    R: PartialEq + std::fmt::Debug,
    M: Fn(&str) -> R,
    C: Fn(&str) -> R,
{
    assert_eq!(
        mine(input),
        claude(input),
        "{label}: the two solutions disagree"
    );
    let t_mine = measure(|| mine(black_box(input)));
    let t_claude = measure(|| claude(black_box(input)));
    print_line(label, t_mine, t_claude);

    let mut total = TOTAL.lock().unwrap();
    total.0 += t_mine;
    total.1 += t_claude;
    total.2 += 1;
}

/// Prints the sums of the times measured since the last call, if there are at least
/// two days (a total of one day would repeat its line), then resets them.
pub fn print_total(label: &str) {
    let mut total = TOTAL.lock().unwrap();
    let (t_mine, t_claude, days) = *total;
    if days >= 2 {
        print_line(label, t_mine, t_claude);
    }
    *total = (Duration::ZERO, Duration::ZERO, 0);
}

fn print_line(label: &str, t_mine: Duration, t_claude: Duration) {
    println!(
        "{label:<11}: mine {:>10}   claude {:>10}   speedup {:>5.1}x",
        format!("{t_mine:.1?}"),
        format!("{t_claude:.1?}"),
        t_mine.as_secs_f64() / t_claude.as_secs_f64()
    );
}

/// Average time of one call to `f`.
/// Runs `f` for about 50 ms to warm up and estimate its speed,
/// then times enough calls to fill about 200 ms.
fn measure<R>(f: impl Fn() -> R) -> Duration {
    let mut n = 0u32;
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(50) {
        black_box(f());
        n += 1;
    }
    let n = 4 * n;
    let t = Instant::now();
    for _ in 0..n {
        black_box(f());
    }
    t.elapsed() / n
}
