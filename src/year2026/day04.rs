pub const TITLE: &str = "Perilous Pier";
const INPUT: &str = include_str!("../../data/year2026/day04/input.txt");

pub fn solve() -> (usize, usize) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (usize, usize) {
    let part1 = input.lines().map(str::as_bytes).map(min_len).sum();
    let all: String = input.lines().collect();
    let part2 = min_len(all.as_bytes());
    (part1, part2)
}

fn min_len(seq: &[u8]) -> usize {
    (1..=seq.len()).find(|&l| can_match(seq, l)).unwrap_or(0)
}

fn can_match(seq: &[u8], len: usize) -> bool {
    for start in 0..len {
        let mut target = None;
        for &c in seq[start..].iter().step_by(len).filter(|&&x| x != b'?') {
            if *target.get_or_insert(c) != c {
                return false;
            }
        }
    }
    true
}

/// Same results as `solve_input`, faster.
///
/// `p` is a valid period iff no shift `d` that is a multiple of `p` puts two
/// different letters face to face (`?` breaks transitivity, so checking only
/// `d = p` is not enough).
pub fn solve_input_claude(input: &str) -> (usize, usize) {
    // Splitting the bytes ourselves is faster than `lines()`.
    let part1 = input
        .as_bytes()
        .split(|&b| b == b'\n')
        .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
        .map(|l| {
            if l.len() <= 8 {
                min_len_swar(l)
            } else {
                min_len_bitset(l.iter().copied(), l.len())
            }
        })
        .sum();
    let all = input.bytes().filter(|&b| b != b'\n' && b != b'\r');
    let part2 = min_len_bitset(all, input.len());
    (part1, part2)
}

/// Sequences of at most 8 bytes: the whole sequence fits in a `u64`, one byte
/// per lane, and a shift by `d` positions is a shift by `8 * d` bits (SWAR).
fn min_len_swar(seq: &[u8]) -> usize {
    let n = seq.len();
    let mut buf = [b'?'; 8];
    buf[..n].copy_from_slice(seq);
    let x = u64::from_le_bytes(buf);
    let letters = nonzero_bytes(x ^ u64::from_le_bytes([b'?'; 8]));
    // Some lane holds two letters (one from x, one from x shifted) that differ.
    let conflict = |d: usize| {
        let shift = 8 * d;
        nonzero_bytes(x ^ (x >> shift)) & letters & (letters >> shift) != 0
    };
    (1..=n)
        .find(|&p| (p..n).step_by(p).all(|d| !conflict(d)))
        .unwrap_or(0)
}

/// Sets the high bit of each byte of `v` that is nonzero, clears everything else.
fn nonzero_bytes(v: u64) -> u64 {
    const LOW7: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH: u64 = 0x8080_8080_8080_8080;
    (((v & LOW7) + LOW7) | v) & HIGH
}

/// Long sequences: conflicts at a shift `d` are detected with bitsets,
/// 64 positions at a time, and cached because many periods share multiples.
/// `max_len` is an upper bound on the length of `seq`, used to size the bitsets.
fn min_len_bitset(seq: impl Iterator<Item = u8>, max_len: usize) -> usize {
    let words = max_len.div_ceil(64);
    let mut slot = [usize::MAX; 256]; // letter -> index in `by_letter`
    let mut by_letter: Vec<Vec<u64>> = Vec::new();
    let mut all_letters = vec![0u64; words];
    let mut n = 0;
    for c in seq {
        if c != b'?' {
            if slot[c as usize] == usize::MAX {
                slot[c as usize] = by_letter.len();
                by_letter.push(vec![0; words]);
            }
            let bit = 1 << (n % 64);
            by_letter[slot[c as usize]][n / 64] |= bit;
            all_letters[n / 64] |= bit;
        }
        n += 1;
    }

    // For each letter: (its positions, positions of the other letters).
    let words = n.div_ceil(64);
    let sets: Vec<(Vec<u64>, Vec<u64>)> = by_letter
        .into_iter()
        .map(|mut a| {
            a.truncate(words);
            let others = all_letters.iter().zip(&a).map(|(l, x)| l & !x).collect();
            (a, others)
        })
        .collect();

    let mut cache: Vec<Option<bool>> = vec![None; n];
    let mut conflict = |d: usize| {
        *cache[d].get_or_insert_with(|| sets.iter().any(|(a, b)| overlaps_shifted(a, b, d)))
    };
    (1..=n)
        .find(|&p| (p..n).step_by(p).all(|d| !conflict(d)))
        .unwrap_or(0)
}

/// Is there an `i` with bit `i` set in `a` and bit `i + d` set in `b`?
fn overlaps_shifted(a: &[u64], b: &[u64], d: usize) -> bool {
    let (q, r) = (d / 64, d % 64);
    (0..b.len().saturating_sub(q)).any(|w| {
        // Word w of `b >> d`, i.e. bits w*64+d .. w*64+d+63 of `b`.
        let mut shifted = b[w + q] >> r;
        if r > 0 && w + q + 1 < b.len() {
            shifted |= b[w + q + 1] << (64 - r);
        }
        a[w] & shifted != 0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let example = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        assert_eq!(
            example
                .lines()
                .map(|l| min_len(l.as_bytes()))
                .collect::<Vec<_>>(),
            [3, 2, 5, 4, 1, 1]
        );
        assert_eq!(solve_input(example).0, 16);
    }

    #[test]
    fn test_part2() {
        let example = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(solve_input(example).1, 16);
    }

    #[test]
    fn test_claude() {
        // Pseudo-random sequences: a random pattern repeated, with some letters
        // replaced by '?' and occasionally one letter corrupted.
        let mut seed = 12345u64;
        let mut rand = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        let colors = b"rgbovy";
        for len in [0, 1, 2, 3, 5, 7, 8, 9, 63, 64, 65, 127, 128, 129, 300, 1000] {
            for period in [1, 2, 3, 7, 50, 200] {
                for wildcard in [0, 50, 90] {
                    let pattern: Vec<u8> = (0..period).map(|_| colors[rand() % 6]).collect();
                    let mut seq: Vec<u8> = (0..len)
                        .map(|i| {
                            if rand() % 100 < wildcard {
                                b'?'
                            } else {
                                pattern[i % period]
                            }
                        })
                        .collect();
                    if len > 0 && rand() % 2 == 0 {
                        seq[rand() % len] = colors[rand() % 6];
                    }
                    let seq = String::from_utf8(seq).unwrap();
                    let expected = min_len(seq.as_bytes());
                    assert_eq!(expected, min_len_bitset(seq.bytes(), len), "{seq}");
                    if len <= 8 {
                        assert_eq!(expected, min_len_swar(seq.as_bytes()), "{seq}");
                    }
                }
            }
        }
        assert_eq!(solve_input(INPUT), solve_input_claude(INPUT));
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 04", INPUT, solve_input, solve_input_claude);
    }
}
