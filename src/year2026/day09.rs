//! Each tile has 4 sides (RIGHT, DOWN, LEFT and UP). Each side can be either `FIXED` (a trace *must* pass this side),
//! `FORBIDDEN` (a trace *cannot* pass by this side), or `FREE` (we can't decide). Two tiles sharing a side
//! share the state of this side. We encode each state in two bits, so that a `code` of a tile is a single byte
//! containing the states of the four sides in order `UULLDDRR`. So a state of a side in a given direction can
//! be obtained using `(code >> (2 * dir)) & 3`.
//!
//! Each trace has two fixed and two forbidden directions defined in `TRACE_CODES`.
//!
//! For part one we use the fact that if a tile has two fixed or two forbidden sides, there is a unique
//! trace that can be placed on it. This check and the unique trace are precomputed in `REPAIRING_RULES`. When
//! a trace is repaired, the sides of its neighbours change and some of them can be repaired too. This process
//! can spread over large regions, like an avalanche.
//!
//! For part 2, we maintain *paths* (chains of traces that connect two damaged tiles). At the beginning there are
//! only empty paths connecting each tile to itself. When a side between two tiles passes from `FREE` to `FIXED`,
//! two paths are merged. At the end of part 1, there are many paths whose ends `a` and `b` are adjacent cells.
//! If we connect them, we create a small loop, so we can forbid the side between `a` and `b`. This can pass the
//! forbidden side of `a` or `b` from one to two and in this case the process from part 1 works again. This, in turn,
//! can create other paths with adjacent ends etc. Eventually all traces are repaired.

use std::{
    cmp::Ordering::{Equal, Greater, Less},
    ops::{Index, IndexMut},
};

use crate::util::{
    itrig::{icos, isin},
    point::Point,
};

pub const TITLE: &str = "Peaceful Parlor";
const INPUT: &str = include_str!("../../data/year2026/day09/input.txt");

// A bunch of useful constants and lookup tables

const FREE: u8 = 0b00;
const FORBIDDEN: u8 = 0b01;
const FIXED: u8 = 0b10;

const FORBIDDEN_MASK: u8 = 0b01_01_01_01;
const FIXED_MASK: u8 = 0b10_10_10_10;

const TRACE_CODES: [u8; 128] = {
    let mut codes = [0; 128];
    codes['#' as usize] = 0b01_01_01_01; // # is an obstruction
    codes['|' as usize] = 0b10_01_10_01; // | connects down and up
    codes['-' as usize] = 0b01_10_01_10; // - connects right and left
    codes['F' as usize] = 0b01_01_10_10; // F connects right and down
    codes['7' as usize] = 0b01_10_10_01; // 7 connects down and left
    codes['L' as usize] = 0b10_01_01_10; // L connects right and up
    codes['J' as usize] = 0b10_10_01_01; // J connects left and up
    codes
};

const REPAIRING_RULES: [u8; 256] = {
    let mut rules = [b'.'; 256];
    let traces = b"|-F7LJ";
    let mut i = 0;
    while i < 256 {
        let mut t = 0;
        while t < traces.len() {
            let c = traces[t];
            if TRACE_CODES[c as usize] & FORBIDDEN_MASK == i as u8 & FORBIDDEN_MASK
                || TRACE_CODES[c as usize] & FIXED_MASK == i as u8 & FIXED_MASK
            {
                rules[i] = c;
                break;
            }
            t += 1;
        }
        i += 1;
    }
    rules
};

const BASE_TIMES: [u8; 128] = {
    let mut times = [0; 128];
    times['|' as usize] = 2;
    times['-' as usize] = 3;
    times['F' as usize] = 5;
    times['7' as usize] = 7;
    times['L' as usize] = 11;
    times['J' as usize] = 13;
    times
};

#[derive(Default, Clone)]
struct Tile {
    code: u8,
    input_val: u8,
    current_val: u8,
    path_end: Point<u16>,
}

struct Grid {
    n: usize,
    tiles: Vec<Tile>,
    damaged: usize,
    path_stack: Vec<(Point<u16>, Point<u16>)>,
    push_paths: bool,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let n = input.lines().count();
        let mut tiles = vec![Tile::default(); n * n];
        for (i, l) in input.lines().enumerate() {
            for (j, b) in l.bytes().enumerate() {
                tiles[i * n + j] = Tile {
                    code: 0,
                    input_val: b,
                    current_val: b'.',
                    path_end: Point(i as u16, j as u16),
                }
            }
        }
        // forbid the borders
        for i in 0..n {
            tiles[i * n + n - 1].code |= FORBIDDEN;
            tiles[(n - 1) * n + i].code |= FORBIDDEN << 2;
            tiles[i * n].code |= FORBIDDEN << 4;
            tiles[i].code |= FORBIDDEN << 6;
        }
        Self {
            n,
            tiles,
            damaged: n * n,
            path_stack: Vec::new(),
            push_paths: false,
        }
    }

    /// This is the heart of part 1
    /// We check if the tile `p` can be repaired and if so,
    /// proceed recursively with its neighbours
    fn try_to_repair(&mut self, p: Point<u16>) {
        let tile = &mut self[p];
        if tile.current_val != b'.' {
            return;
        }
        let val = if tile.input_val != b'.' {
            tile.input_val
        } else {
            REPAIRING_RULES[tile.code as usize]
        };
        if val == b'.' {
            return;
        }
        // At this point the tile can be repaired
        tile.current_val = val;
        let new_code = TRACE_CODES[val as usize];
        self.damaged -= 1;
        for dir in 0..4 {
            // Note that the code of a tile can change from one iteration
            // to another because of the recursive calls. That's why we
            // use the actual code and not a snapshot of it taken before the loop.
            // This was a cause of a bug at the beginning.
            let tile = &mut self[p];
            // Only the neighbors that share a FREE side are impacted
            if (tile.code >> (dir << 1)) & 0b11 != FREE {
                continue;
            }
            // Borders are FORBIDDEN, so the neighbour always exists
            let nbr = Point(
                p.0.wrapping_add_signed(isin(dir) as i16),
                p.1.wrapping_add_signed(icos(dir) as i16),
            );
            let dir_nbr = (dir + 2) & 3;
            let v_nbr = (new_code >> (dir << 1)) & 0b11;
            tile.code |= v_nbr << (dir << 1);
            // When we fix a free side between two neighbours,
            // two paths are merged on the fly
            if v_nbr == FIXED {
                self.merge_paths(p, nbr);
            }
            self[nbr].code |= v_nbr << (dir_nbr << 1);
            self.try_to_repair(nbr);
        }
    }

    /// `p1` and `p2` are neighbours and we just decided that
    /// their common side will be FIXED. So we merge the two paths
    /// that end in each of them.
    fn merge_paths(&mut self, p1: Point<u16>, p2: Point<u16>) {
        let a = self[p1].path_end;
        let b = self[p2].path_end;
        self[a].path_end = b;
        self[b].path_end = a;
        if self.push_paths && a.manhattan_dist(b) == 1 {
            // paths with adjacent ends are stored for part 2
            self.path_stack.push((a, b));
        }
    }

    fn repair1(&mut self) {
        for i in 0..self.n {
            for j in 0..self.n {
                self.try_to_repair(Point(i as u16, j as u16));
            }
        }
    }

    fn repair2(&mut self) {
        self.push_adj_paths();
        while self.damaged > 0 {
            let Some((a, b)) = self.path_stack.pop() else {
                break;
            };
            // The ends of this path can be repaired after it had been pushed in the stack
            if self[a].current_val != b'.' || self[b].current_val != b'.' {
                continue;
            }
            // Determine the direction from a to b
            let dir = match (a.0.cmp(&b.0), a.1.cmp(&b.1)) {
                (Equal, Less) => 0, // RIGHT
                (Less, _) => 1,     // DOWN
                (Equal, _) => 2,    // LEFT
                (Greater, _) => 3,  // UP
            };
            // The two ends of a path are adjacent cells, connecting them will create a small loop.
            // So we can forbid the side between them.
            self[a].code |= FORBIDDEN << (dir << 1);
            let dir = (dir + 2) & 3;
            self[b].code |= FORBIDDEN << (dir << 1);
            self.try_to_repair(a);
            self.try_to_repair(b);
        }
    }

    /// Switch to part 2 mode:
    /// Fill the stack with paths with adjacent ends, then keep pushing new ones
    fn push_adj_paths(&mut self) {
        for i in 0..self.n {
            for j in 0..self.n {
                let p = Point(i as u16, j as u16);
                let tile = &self[p];
                if tile.current_val != b'.' {
                    continue;
                }
                let other_end = tile.path_end;
                debug_assert_eq!(self[other_end].current_val, b'.');
                // Each path is seen twice, push it only once
                if p.manhattan_dist(other_end) == 1 && (p.0, p.1) < (other_end.0, other_end.1) {
                    self.path_stack.push((p, other_end));
                }
            }
        }
        self.push_paths = true;
    }

    /// A kind of hash, used to certify that we have the correct solution
    fn print_time(&self) -> u64 {
        let mut total = 0;
        for (i, row) in self.tiles.chunks_exact(self.n).enumerate() {
            for (j, tile) in row.iter().enumerate() {
                let base = u64::from(BASE_TIMES[tile.current_val as usize]);
                total += (1 + i + 1000 * j) as u64 * base;
            }
        }
        total
    }
}

impl Index<Point<u16>> for Grid {
    type Output = Tile;
    fn index(&self, p: Point<u16>) -> &Tile {
        // With a flat grid, a column out of range would silently land on the next row
        debug_assert!((p.1 as usize) < self.n);
        &self.tiles[p.0 as usize * self.n + p.1 as usize]
    }
}

impl IndexMut<Point<u16>> for Grid {
    fn index_mut(&mut self, p: Point<u16>) -> &mut Tile {
        debug_assert!((p.1 as usize) < self.n);
        &mut self.tiles[p.0 as usize * self.n + p.1 as usize]
    }
}

pub fn solve() -> (u64, u64) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u64, u64) {
    let mut grid = Grid::parse(input);
    grid.repair1();
    let part1 = grid.print_time();
    grid.repair2();
    debug_assert_eq!(grid.damaged, 0);
    let part2 = grid.print_time();
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TINY_EXAMPLE: &str = "\
F-7
|#|
L-J
";
    const SMALL_EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";
    const MEDIUM_EXAMPLE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn test_all() {
        assert_eq!(solve_input(TINY_EXAMPLE), (50104, 50104));

        assert_eq!(solve_input(SMALL_EXAMPLE), (290521, 662985));
        assert_eq!(solve_input(MEDIUM_EXAMPLE), (1853455, 2663193));
    }
}
