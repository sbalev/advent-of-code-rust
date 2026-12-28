pub const TITLE: &str = "Red-Nosed Reports";
const INPUT: &str = include_str!("../../data/year2024/day02/input.txt");

pub fn solve() -> (u32, u32) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u32, u32) {
    let mut part1 = 0;
    let mut part2 = 0;
    let mut report = Vec::<i32>::new();
    for line in input.lines() {
        report.clear();
        report.extend(
            line.split_ascii_whitespace()
                .map(|s| s.parse::<i32>().unwrap()),
        );
        let (safe, i) = is_safe(&report);
        if safe {
            part1 += 1;
        } else if is_safe2(&report, i) {
            part2 += 1;
        }
    }
    (part1, part1 + part2)
}

fn is_safe(report: &[i32]) -> (bool, usize) {
    let (d_min, d_max) = d_min_max(report[0], report[1]);
    for i in 0..report.len() - 1 {
        let d = report[i] - report[i + 1];
        if d < d_min || d > d_max {
            return (false, i);
        }
    }
    (true, 0)
}

fn is_safe2(report: &[i32], i: usize) -> bool {
    let n = report.len();
    if i == n - 2 {
        true
    } else if i == 0 {
        let (safe, _) = is_safe(&report[1..]);
        safe
    } else {
        println!("{:?} {:?}", report, i);
        false
    }
}

fn d_min_max(x: i32, y: i32) -> (i32, i32) {
    if x < y {
        (-3, -1)
    } else {
        (1, 3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let example = "\
7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9
";
        assert_eq!((2, 4), solve_input(example));
    }
}
