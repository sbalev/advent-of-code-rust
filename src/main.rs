use std::{
    env,
    io::IsTerminal,
    time::{Duration, Instant},
};

/// A day's `solve()` with both answers converted to `String`.
type Solver = fn() -> (String, String);

/// Builds the list of `(name, solver)` pairs, e.g. `("year2026::day08", <fn>)`.
/// Each solver converts its answers to `String`, so days returning different
/// types (`u32`, `usize`, `String`...) can live in the same array.
macro_rules! days {
    ($($year:ident::$day:ident),* $(,)?) => {
        [$(
            (
                concat!(stringify!($year), "::", stringify!($day)),
                || {
                    let (part1, part2) = aoc::$year::$day::solve();
                    (part1.to_string(), part2.to_string())
                },
            )
        ),*]
    };
}

fn main() {
    let days: &[(&str, Solver)] = &days![
        year2023::day01,
        year2023::day02,
        year2023::day03,
        year2023::day04,
        year2023::day05,
        year2023::day06,
        year2023::day07,
        year2024::day01,
        //year2024::day02,
        year2026::day01,
        year2026::day02,
        year2026::day03,
        year2026::day04,
        year2026::day05,
        year2026::day06,
        year2026::day07,
        year2026::day08,
    ];

    // No argument: run everything.
    let filter = env::args().nth(1).unwrap_or_default();

    // add style to output
    let color = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    let (bold, dim, green, reset) = if color {
        ("\x1b[1m", "\x1b[2m", "\x1b[32m", "\x1b[0m")
    } else {
        ("", "", "", "")
    };

    let mut count = 0;
    let mut total_time = Duration::ZERO;
    for (name, solve) in days.iter().filter(|(name, _)| name.starts_with(&filter)) {
        count += 1;
        let start = Instant::now();
        let (part1, part2) = solve();
        let elapsed = start.elapsed();
        total_time += elapsed;
        println!("{bold}{green}{name}{reset}");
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
