const INPUT: &str = include_str!("../../data/year2026/day02/input.txt");

const WAYPOINTS: &[u8; 6] = b"roygbv";

pub fn solve() -> (u32, u32) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u32, u32) {
    // remove the trailing '\n'
    let input = input.trim();
    (part1(input), part2(input))
}

fn part1(prog: &str) -> u32 {
    let mut prev = 0; // starts at 'r'
    let mut cur;
    let mut total = 0;
    for b in prog.as_bytes() {
        cur = decode(b);
        total += dist(prev, cur);
        prev = cur;
    }
    total
}

fn part2(prog: &str) -> u32 {
    let x = decode(
        WAYPOINTS
            .iter()
            .skip(1)
            .find(|c| prog.as_bytes().contains(*c))
            .unwrap(),
    );
    6 * prog.len() as u32 - dist(x, 0)
}

#[inline]
fn decode(instr: &u8) -> u32 {
    WAYPOINTS.iter().position(|w| w == instr).unwrap() as u32
}

#[inline]
fn dist(from: u32, to: u32) -> u32 {
    if to > from {
        to - from
    } else {
        6 + to - from
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let example = ["obbvb", "roygbv", "vbgyor", "vvvvvv"];
        let results = example.iter().map(|p| part1(p)).collect::<Vec<_>>();
        assert_eq!(results, vec![16, 11, 30, 35]);

        let example = ["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
        let results = example.iter().map(|p| part2(p)).collect::<Vec<_>>();
        assert_eq!(results, vec![32, 33, 55, 103]);
    }
}
