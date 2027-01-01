#![feature(iter_array_chunks)]

/// The list of days run by `main` and benchmarked in `benches/benchmarks.rs`.
/// Add each new day here, next to its `pub mod` below.
///
/// `with_days!(m)` expands to `m! { year2023 { day01, day02, ... } year2024 { ... } ... }`:
/// a macro can't hand a list over directly, so each user passes the macro that
/// turns the list into what it needs.
#[macro_export]
macro_rules! with_days {
    ($callback:ident) => {
        $callback! {
            year2023 { day01, day02, day03, day04, day05, day06, day07 }
            year2024 { day01, /* day02, */ }
            year2026 { day01, day02, day03, day04, day05, day06, day07, day08, day09, day10 }
        }
    };
}

pub mod util {
    pub mod bucket_queue;
    pub mod grid;
    pub mod itrig;
    pub mod point;
    pub mod timing;

    pub use bucket_queue::BucketQueue;
}

pub mod year2023 {
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
    pub mod day06;
    pub mod day07;
}

pub mod year2024 {
    pub mod day01;
    pub mod day02;
}

pub mod year2026 {
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
    pub mod day06;
    pub mod day07;
    pub mod day08;
    pub mod day09;
    pub mod day10;

    #[cfg(test)]
    mod tests {
        #[test]
        #[ignore] // timing only, see crate::util::timing
        fn timing_totals() {
            crate::util::timing::print_total("2026 total");
        }
    }
}
