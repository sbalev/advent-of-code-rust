pub const TITLE: &str = "Foggy Forest";
const INPUT: &str = include_str!("../../data/year2026/day03/input.txt");

struct Forest<'a> {
    map: &'a [u8],          // the input
    m: usize,               // number of rows
    n: usize,               // number of columns
    trees: Vec<Vec<usize>>, // for each row, a list of columns with trees
}

impl<'a> Forest<'a> {
    fn parse(map: &'a str) -> Self {
        let map = map.as_bytes();
        let n = map.iter().position(|&b| b == b'\n').unwrap();
        let m = map.len() / (n + 1);
        let trees = map
            .chunks(n + 1)
            .map(|r| {
                r.iter()
                    .enumerate()
                    .filter_map(|(c, &b)| (b == b'#').then_some(c))
                    //.filter(|&(_, &b)| b == b'#')
                    //.map(|(c, _)| c)
                    .collect()
            })
            .collect();
        Self { map, m, n, trees }
    }

    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.map[row * (self.n + 1) + col] == b'#'
    }

    fn aligned_squares(&self) -> u32 {
        let mut squares = 0;
        for (row, cols) in self.trees.iter().enumerate() {
            for (i, &c1) in cols.iter().enumerate() {
                for &c2 in &cols[i + 1..] {
                    let side = c2 - c1;
                    if row + side >= self.m {
                        break;
                    }
                    if self.is_tree(row + side, c1) && self.is_tree(row + side, c2) {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }

    fn rotated_squares(&self) -> u32 {
        let mut squares = 0;
        for (r1, cols1) in self.trees.iter().enumerate() {
            for &c1 in cols1 {
                // scan everything below and to the right of (r1, c1)
                for (delta_r, cols2) in (1..).zip(&self.trees[r1 + 1..]) {
                    if c1 < delta_r {
                        break;
                    }
                    let index = cols2.partition_point(|&c| c <= c1);
                    for &c2 in &cols2[index..] {
                        let delta_c = c2 - c1;
                        if r1 + delta_r + delta_c >= self.m {
                            break;
                        }
                        if self.is_tree(r1 + delta_c, c1 - delta_r)
                            && self.is_tree(r1 + delta_r + delta_c, c2 - delta_r)
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }
}

pub fn solve() -> (u32, u32) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u32, u32) {
    let forest = Forest::parse(input);
    let part1 = forest.aligned_squares();
    (part1, part1 + forest.rotated_squares())
}

/// Words per bitset line: grids up to 192 columns and rows.
const W: usize = 3;
/// Bit offset in column and diagonal bitsets, so that shifted reads never start below 0.
const OFF: usize = 64 * W;

fn set_bit(bits: &mut [u64], i: usize) {
    bits[i / 64] |= 1 << (i % 64);
}

/// Reads `64 * W` bits of `bits` starting at bit `start`.
fn read_bits(bits: &[u64], start: usize) -> [u64; W] {
    let (q, s) = (start / 64, start % 64);
    // `<< 1 << (63 - s)` instead of `<< (64 - s)`, which would overflow when s == 0
    std::array::from_fn(|k| (bits[q + k] >> s) | (bits[q + k + 1] << 1 << (63 - s)))
}

/// Same counting as `solve_input`, but bit-parallel.
///
/// Every square, aligned or rotated, has exactly one "top edge" p -> q with
/// q - p = (dr, dc), dr >= 0, dc >= 1. Its two other corners are p + (dc, -dr)
/// and q + (dc, -dr). dr = 0 gives the aligned squares.
///
/// For a fixed tree p = (ri, ci) and a fixed dr, every candidate q lies in row
/// rj = ri + dr, and each of the three remaining conditions becomes a bitset
/// indexed by cj (with dc = cj - ci):
/// - q = (rj, cj) is a tree: the bitset of row rj;
/// - (ri + dc, ci - dr) is a tree: column ci - dr, read from row ri - ci;
/// - (rj + dc, cj - dr) is a tree: the diagonal row - col = rj + dr - ci,
///   read from col -dr.
///
/// One AND + popcount over W words then counts all the squares for (p, dr).
/// That is O(trees * rows * W) word operations instead of O(trees^2) lookups.
pub fn solve_input_claude(input: &str) -> (u32, u32) {
    let map = input.as_bytes();
    let n = map.iter().position(|&b| b == b'\n').unwrap();
    let m = map.len() / (n + 1);
    assert!(n <= OFF && m <= OFF, "grid too large");

    // rows[r]: bit c.  cols[c]: bit r + OFF.  diags[r - c + n - 1]: bit c + OFF.
    // Everything outside the grid reads as 0, so no bounds checks on dc.
    let mut rows = vec![[0u64; W]; m];
    let mut cols = vec![[0u64; 3 * W]; n];
    let mut diags = vec![[0u64; 2 * W + 1]; m + n - 1];
    let mut trees = Vec::new();
    for (r, line) in map.chunks(n + 1).enumerate() {
        for (c, _) in line[..n].iter().enumerate().filter(|&(_, &b)| b == b'#') {
            set_bit(&mut rows[r], c);
            set_bit(&mut cols[c], r + OFF);
            set_bit(&mut diags[r + n - 1 - c], c + OFF);
            trees.push((r, c));
        }
    }

    let (mut aligned, mut rotated) = (0, 0);
    for &(ri, ci) in &trees {
        // Mask of columns cj > ci, i.e. dc >= 1.
        let right: [u64; W] = std::array::from_fn(|k| match (ci + 1).checked_sub(64 * k) {
            None => !0,
            Some(s) if s < 64 => !0 << s,
            Some(_) => 0,
        });
        // dr <= ci keeps ci - dr >= 0; rj = ri + dr must be a row.
        for dr in 0..=ci.min(m - 1 - ri) {
            let rj = ri + dr;
            // The diagonal index grows with dr: past the last one, no square is possible.
            let Some(diag) = diags.get(rj + dr + n - 1 - ci) else {
                break;
            };
            let col = read_bits(&cols[ci - dr], ri + OFF - ci);
            let diag = read_bits(diag, OFF - dr);
            let row = &rows[rj];
            let count: u32 = (0..W)
                .map(|k| (row[k] & right[k] & col[k] & diag[k]).count_ones())
                .sum();
            if dr == 0 {
                aligned += count;
            } else {
                rotated += count;
            }
        }
    }
    (aligned, aligned + rotated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let examples = [
            "\
#.###
.##.#
##.##
.#.#.
.##.#
",
            "\
#..#
.##.
.##.
#..#
",
            "\
#...#
.....
..#.#
.....
#.#.#
",
            "\
.##..
.##.#
.....
#.##.
..##.
",
            "\
#.#.#
.....
#.#.#
.....
#.#.#
",
            "\
#####
#####
#####
#####
#####
",
        ];
        assert_eq!(
            examples.map(|m| Forest::parse(m).aligned_squares()),
            [1, 2, 2, 2, 5, 30]
        );
    }

    #[test]
    fn test_part2() {
        let examples = [
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
            "\
#.###
.##.#
##.##
.#.#.
.##.#
",
            "\
#######
#######
#######
#######
#######
#######
#######
",
        ];
        assert_eq!(
            examples.map(|m| {
                let f = Forest::parse(m);
                f.aligned_squares() + f.rotated_squares()
            }),
            [6, 6, 5, 196]
        );
    }

    #[test]
    fn test_claude() {
        // Pseudo-random grids of various shapes and densities, including > 128 columns.
        let mut seed = 12345u64;
        let mut rand = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        for (m, n) in [
            (1, 1),
            (1, 7),
            (7, 1),
            (5, 9),
            (9, 5),
            (40, 40),
            (150, 140),
            (130, 192),
        ] {
            for density in [10, 50, 100] {
                let grid: String = (0..m)
                    .map(|_| {
                        let mut line: String = (0..n)
                            .map(|_| if rand() % 100 < density { '#' } else { '.' })
                            .collect();
                        line.push('\n');
                        line
                    })
                    .collect();
                assert_eq!(
                    solve_input(&grid),
                    solve_input_claude(&grid),
                    "{m}x{n} {density}%"
                );
            }
        }
        assert_eq!(solve_input(INPUT), solve_input_claude(INPUT));
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 03", INPUT, solve_input, solve_input_claude);
    }
}
