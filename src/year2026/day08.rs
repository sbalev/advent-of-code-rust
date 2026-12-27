const INPUT: &str = include_str!("../../data/year2026/day08/input.txt");

const BIG_SHIFT: usize = 100000000000000;

pub fn solve() -> (String, String) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (String, String) {
    let mut it = input.split_ascii_whitespace();
    let seed = it.nth(1).unwrap().as_bytes();
    let start = it.nth(2).unwrap().parse::<usize>().unwrap() - 1; // input indices are 1-based
    let length = it.nth(2).unwrap().parse().unwrap();
    let part1 = password(seed, start, length);
    let part2 = password(seed, start + BIG_SHIFT, length);
    (part1, part2)
}

fn password(seed: &[u8], start: usize, length: usize) -> String {
    let seed_len = seed.len();
    (start..start + length)
        .map(|pos| seed[initial_pos(pos, seed_len)] as char)
        .collect()
}

/// Traces `pos` back to its position in the seed
fn initial_pos(mut pos: usize, seed_len: usize) -> usize {
    while pos >= seed_len {
        let q = pos - seed_len; // position relative to the end of the seed
        let n = ((1 + 8 * q).isqrt() - 1) / 2; // index of the block containing q

        // Block n is at n * (n + 1) / 2 .. (n + 1) * (n + 2) / 2 (q values)
        // It contains the characters at positions n..=2*n in reverse order
        // so q maps to 2n - (q - n(n+1)/2) = n(n+5)/2 - q
        pos = n * (n + 5) / 2 - q;
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sq() {
        for q in 0..1_000_000usize {
            let n = ((1 + 8 * q).isqrt() - 1) / 2;
            let left = n * (n + 1) / 2;
            let right = (n + 1) * (n + 2) / 2;
            assert!(left <= q && q < right);
        }
    }

    #[test]
    fn test_password() {
        let seed = "abcde";
        let mut big_string = String::from(seed);
        let seed = seed.as_bytes();
        for step in 1..=11 {
            let extension: String = big_string[step - 1..2 * step - 1].chars().rev().collect();
            big_string.push_str(&extension);
        }
        assert_eq!(
            big_string,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
        for start in 0..=60 {
            for length in 1..=10 {
                assert_eq!(
                    password(seed, start, length),
                    big_string[start..start + length]
                );
            }
        }
    }

    #[test]
    fn test_example() {
        let example = "\
Seed: abcde
Password start: 60
Password length: 8
";
        let (part1, part2) = solve_input(example);
        assert_eq!(part1, "dceacbed");
        assert_eq!(part2, "edebcaac")
    }
}
