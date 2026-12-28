use std::collections::HashMap;

pub const TITLE: &str = "Dusty Shed";
const INPUT: &str = include_str!("../../data/year2026/day01/input.txt");

pub fn solve() -> (u32, u32) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u32, u32) {
    let mut freq = HashMap::<u32, u32>::new();
    input.lines().map(|l| l.parse().unwrap()).for_each(|id| {
        freq.entry(id).and_modify(|cnt| *cnt += 1).or_insert(1);
    });
    let mut entries = freq.into_iter().collect::<Vec<_>>();
    entries.sort_unstable_by_key(|(_, f)| *f);
    let part1 = entries.iter().rev().take(3).map(|(id, _)| id).product();
    let part2 = entries.iter().take(3).map(|(id, _)| id).product();
    (part1, part2)
}

/// Assumes every line is exactly 3 digits followed by '\n'.
pub fn solve_input_claude(input: &str) -> (u32, u32) {
    // Count occurrences in a flat array, 4 bytes per line.
    const OFFSET: usize = 111 * b'0' as usize;
    let mut freq = [0u16; 1000];
    for c in input.as_bytes().as_chunks::<4>().0 {
        freq[100 * c[0] as usize + 10 * c[1] as usize + c[2] as usize - OFFSET] += 1;
    }

    // One pass keeping the 3 most and 3 least frequent ids, as (freq, id), sorted.
    let mut top = [(0u16, 0u32); 3]; // descending by freq
    let mut bot = [(u16::MAX, 0u32); 3]; // ascending by freq
    for (id, &f) in freq.iter().enumerate() {
        if f == 0 {
            continue;
        }
        let e = (f, id as u32);
        if f > top[2].0 {
            top[2] = e;
            if top[2].0 > top[1].0 {
                top.swap(1, 2);
            }
            if top[1].0 > top[0].0 {
                top.swap(0, 1);
            }
        }
        if f < bot[2].0 {
            bot[2] = e;
            if bot[2].0 < bot[1].0 {
                bot.swap(1, 2);
            }
            if bot[1].0 < bot[0].0 {
                bot.swap(0, 1);
            }
        }
    }
    let part1 = top.iter().map(|&(_, id)| id).product();
    let part2 = bot.iter().map(|&(_, id)| id).product();
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let example = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        assert_eq!((186276, 193050), solve_input(example));
        assert_eq!(solve_input(INPUT), solve_input_claude(INPUT));
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 01", INPUT, solve_input, solve_input_claude);
    }
}
