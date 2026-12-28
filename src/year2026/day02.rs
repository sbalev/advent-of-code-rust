pub const TITLE: &str = "Fulminating Farmland";
const INPUT: &str = include_str!("../../data/year2026/day02/input.txt");

const WAYPOINTS: &[u8; 6] = b"roygbv";

pub fn solve() -> (u32, u32) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u32, u32) {
    // remove the trailing '\n'
    let input = input.trim_end();
    (part1(input), part2(input))
}

fn part1(prog: &str) -> u32 {
    let mut prev = 0; // starts at 'r'
    let mut total = 0;
    for b in prog.bytes() {
        let cur = decode(b);
        total += dist(prev, cur);
        prev = cur;
    }
    total
}

fn part2(prog: &str) -> u32 {
    let penalty = WAYPOINTS[1..]
        .iter()
        .position(|c| prog.as_bytes().contains(c))
        .map_or(0, |i| 5 - i as u32);
    6 * prog.len() as u32 - penalty
}

#[inline]
fn decode(instr: u8) -> u32 {
    WAYPOINTS.iter().position(|&w| w == instr).unwrap() as u32
}

#[inline]
fn dist(from: u32, to: u32) -> u32 {
    if to > from {
        to - from
    } else {
        6 + to - from
    }
}

/// Byte -> waypoint index, built at compile time.
const RANK: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < WAYPOINTS.len() {
        t[WAYPOINTS[i] as usize] = i as u8;
        i += 1;
    }
    t
};

/// Single pass, no branches in the loop.
///
/// Part 1: the sum of `to - from` over all moves telescopes to `last - 0`,
/// and each move with `to <= from` adds a full lap of 6 on top of that.
/// Part 2: a bitmask of the colors present replaces the repeated `contains` scans.
pub fn solve_input_claude(input: &str) -> (u32, u32) {
    let prog = input.trim_end().as_bytes();
    let mut prev = 0u8;
    let mut laps = 0u32;
    let mut seen = 0u32;
    for &b in prog {
        let cur = RANK[b as usize];
        laps += (cur <= prev) as u32;
        seen |= 1 << cur;
        prev = cur;
    }
    let part1 = prev as u32 + 6 * laps;

    // Lowest color present other than 'r'; none -> no penalty.
    let others = seen >> 1;
    let penalty = if others == 0 {
        0
    } else {
        5 - others.trailing_zeros()
    };
    let part2 = 6 * prog.len() as u32 - penalty;
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let example1 = ["obbvb", "roygbv", "vbgyor", "vvvvvv"];
        assert_eq!(example1.map(part1), [16, 11, 30, 35]);

        let example2 = [
            "rybryb",
            "vrvbvg",
            "groovyyoyo",
            "roygbvroygbvroygbv",
            "rrr",
        ];
        assert_eq!(example2.map(part2), [32, 33, 55, 103, 18]);

        for p in example1.into_iter().chain(example2) {
            assert_eq!(solve_input(p), solve_input_claude(p), "{p}");
        }
        assert_eq!(solve_input(INPUT), solve_input_claude(INPUT));
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 02", INPUT, solve_input, solve_input_claude);
    }
}
