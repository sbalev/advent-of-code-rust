pub const TITLE: &str = "Word Pass";
const INPUT: &str = include_str!("../../data/year2026/day08/input.txt");

const BIG_SHIFT: usize = 100000000000000;

pub fn solve() -> (String, String) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (String, String) {
    let (seed, start, length) = parse(input);
    let part1 = password(seed, start, length);
    let part2 = password(seed, start + BIG_SHIFT, length);
    (part1, part2)
}

/// Returns the seed, the 0-based start position of the password and its length
fn parse(input: &str) -> (&[u8], usize, usize) {
    let mut it = input.split_ascii_whitespace();
    let seed = it.nth(1).unwrap().as_bytes();
    let start = it.nth(2).unwrap().parse::<usize>().unwrap() - 1; // input indices are 1-based
    let length = it.nth(2).unwrap().parse().unwrap();
    (seed, start, length)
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

/// Faster version: instead of tracing each character back on its own, traces back
/// whole ranges. The characters of a range that lie in one block come from one range
/// of earlier characters, in reverse order, so the password is usually traced back
/// with one `isqrt` per level instead of one per character.
pub fn solve_input_claude(input: &str) -> (String, String) {
    let (seed, start, length) = parse(input);
    let password = |start| {
        let mut out = Vec::with_capacity(length);
        claude_copy(seed, start, length, &mut out);
        String::from_utf8(out).unwrap()
    };
    (password(start), password(start + BIG_SHIFT))
}

/// Appends the characters at positions `start..start + len` of the extended string to `out`.
fn claude_copy(seed: &[u8], start: usize, len: usize, out: &mut Vec<u8>) {
    let s = seed.len();
    let end = start + len;
    let mut pos = start;
    if pos < s {
        let e = end.min(s);
        out.extend_from_slice(&seed[pos..e]);
        pos = e;
    }
    while pos < end {
        let q = pos - s;
        let n = ((1 + 8 * q).isqrt() - 1) / 2;
        // The part of the range in block n: positions pos..seg_end
        let seg_end = end.min(s + (n + 1) * (n + 2) / 2);
        let seg_len = seg_end - pos;
        // Its last character comes from the lowest source position
        let src = n * (n + 5) / 2 - (q + seg_len - 1);
        let m = out.len();
        claude_copy(seed, src, seg_len, out);
        out[m..].reverse();
        pos = seg_end;
    }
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

    #[test]
    fn test_claude() {
        let seeds: [&[u8]; 3] = [b"ab", b"abcde", b"gsvckrtf"];
        for seed in seeds {
            for base in [0, 1_000, 1_000_000_007, BIG_SHIFT] {
                for start in base..base + 300 {
                    for len in [1, 2, 7, 16, 50] {
                        let mut out = Vec::new();
                        claude_copy(seed, start, len, &mut out);
                        assert_eq!(String::from_utf8(out).unwrap(), password(seed, start, len));
                    }
                }
            }
        }
        assert_eq!(solve_input(INPUT), solve_input_claude(INPUT));
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 08", INPUT, solve_input, solve_input_claude);
    }
}
