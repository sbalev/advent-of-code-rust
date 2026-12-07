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
}
