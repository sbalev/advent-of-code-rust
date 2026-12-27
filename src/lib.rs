#![feature(iter_array_chunks)]

pub mod util {
    pub mod grid;
    pub mod point;
    pub mod timing;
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

    #[cfg(test)]
    mod tests {
        #[test]
        #[ignore] // timing only, see crate::util::timing
        fn timing_totals() {
            crate::util::timing::print_total("2026 total");
        }
    }
}
