#![feature(test)]

extern crate test;

/// Generates one benchmark per day from the list given by `aoc::with_days!`,
/// in a module per year, so that the benchmark of a day is named like the day:
/// `year2026::day08`. Run one day or a whole year with
/// `cargo bench year2026::day08` or `cargo bench year2026::`.
macro_rules! benches {
    ($($year:ident { $($day:ident),* $(,)? })*) => {
        $(
            mod $year {
                $(
                    #[bench]
                    fn $day(b: &mut test::Bencher) {
                        b.iter(aoc::$year::$day::solve);
                    }
                )*
            }
        )*
    };
}

aoc::with_days!(benches);
