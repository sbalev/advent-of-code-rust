use std::{
    env,
    io::IsTerminal,
    time::{Duration, Instant},
};

struct Day {
    /// Module path, e.g. `year2026::day08`.
    name: &'static str,
    title: &'static str,
    /// The day's `solve()` with both answers converted to `String`.
    solve: fn() -> (String, String),
}

/// Builds the array of `Day`s from the list given by `aoc::with_days!`.
/// Each solver converts its answers to `String`, so days returning different
/// types (`u32`, `usize`, `String`...) can live in the same array.
macro_rules! days {
    ($($year:ident { $($day:ident),* $(,)? })*) => {
        [$($(
            Day {
                name: concat!(stringify!($year), "::", stringify!($day)),
                title: aoc::$year::$day::TITLE,
                solve: || {
                    let (part1, part2) = aoc::$year::$day::solve();
                    (part1.to_string(), part2.to_string())
                },
            },
        )*)*]
    };
}

fn main() {
    let days = aoc::with_days!(days);

    // No argument: run everything.
    let filter = env::args().nth(1).unwrap_or_default();

    // add style to output
    let color = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    let (bold, dim, green, yellow, reset) = if color {
        ("\x1b[1m", "\x1b[2m", "\x1b[32m", "\x1b[33m", "\x1b[0m")
    } else {
        ("", "", "", "", "")
    };

    let mut count = 0;
    let mut total_time = Duration::ZERO;
    for day in days.iter().filter(|day| day.name.starts_with(&filter)) {
        count += 1;
        let start = Instant::now();
        let (part1, part2) = (day.solve)();
        let elapsed = start.elapsed();
        total_time += elapsed;
        println!(
            "{bold}{green}{}{reset} {yellow}{}{reset}",
            day.name, day.title
        );
        println!("  {dim}Part 1:{reset} {bold}{part1}{reset}");
        println!("  {dim}Part 2:{reset} {bold}{part2}{reset}");
        println!("  {dim}Time  : {elapsed:.1?}{reset}");
        println!();
    }
    if count == 0 {
        eprintln!("No day matches {filter:?}");
        std::process::exit(1);
    } else if count > 1 {
        println!("{dim}Total time: {total_time:.2?}{reset}");
    }
}
