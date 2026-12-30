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
//! forbidden sides of `a` or `b` (or both of them) from one to two and in this case the process from part 1 works 
//! again. This, in turn, can create other paths with adjacent ends etc. Eventually all traces are repaired.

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

// ---------------------------------------------------------------------------
// Claude's version: same deductions, different machinery.
//
// - The grid is flat and padded with one ring of extra cells, so a neighbour is
//   just `t ± 1` or `t ± w` and no coordinates are ever computed.
// - The four fields live in separate arrays (codes, values, path ends), so the
//   hot loop only touches the bytes it needs.
// - What the input says is applied in a few sweeps over the grid, so only the
//   tiles deduced later go through the avalanche.
// - The avalanche runs from an explicit FIFO queue instead of recursion. A tile
//   is *resolved* (its value is known) when it is pushed, and *processed* (its
//   sides are propagated) when it is popped. A side is handled by whichever of its
//   two tiles is processed first: the other one then sees it is no longer FREE.
//   The fixpoint does not depend on the order, so part 1 gives the same result.
// - Path merges don't depend on the order either: each link is merged once, and a
//   tile takes part in at most two merges, so when a link is merged both of its
//   tiles still end their paths and their `end` is valid.
// - The branches whose outcome is a coin flip are replaced by arithmetic.
// ---------------------------------------------------------------------------

pub fn solve_input_claude(input: &str) -> (u64, u64) {
    let mut g = ClaudeGrid::parse(input);
    g.drain();
    let part1 = g.print_time();
    g.part2();
    let part2 = g.print_time();
    (part1, part2)
}

struct ClaudeGrid {
    n: usize,
    /// Row length, including the padding: `n + 2`
    w: usize,
    /// Side states of each tile, encoded as in `Tile::code`
    code: Vec<u8>,
    /// `b'.'` while a tile is unresolved; the padding is `b'#'`
    val: Vec<u8>,
    /// For a tile that ends a path, the other end of the path
    end: Vec<u16>,
    /// Resolved tiles that are not processed yet: `queue[head..tail]`.
    /// Each tile is pushed at most once, so `w * w` entries are enough
    /// and the queue never needs to wrap around.
    queue: Vec<u16>,
    head: usize,
    tail: usize,
    /// Paths whose two ends are adjacent (part 2)
    paths: Vec<(u16, u16)>,
    push_paths: bool,
    /// Neighbour offset in each direction RIGHT, DOWN, LEFT, UP
    offsets: [isize; 4],
}

impl ClaudeGrid {
    fn parse(input: &str) -> Self {
        let n = input.lines().count();
        let w = n + 2;
        // tile indices are stored as u16
        assert!(w * w <= 1 << 16, "grid too large");
        let mut val = vec![b'#'; w * w];
        for (i, line) in input.lines().enumerate() {
            let row = (i + 1) * w + 1;
            val[row..row + n].copy_from_slice(line.as_bytes());
        }
        let mut g = Self {
            n,
            w,
            code: vec![0; w * w],
            val,
            end: (0..(w * w) as u16).collect(),
            queue: vec![0; w * w],
            head: 0,
            tail: 0,
            paths: Vec::new(),
            push_paths: false,
            offsets: [1, w as isize, -1, -(w as isize)],
        };
        g.init_from_input();
        g
    }

    /// Applies what the input says, instead of sending every known tile
    /// through the queue. The code of a tile is its own trace code (0 for a
    /// damaged tile) combined with what its four neighbours say about the shared
    /// sides. The padding is `#`, so the borders come out FORBIDDEN for free.
    /// Then known traces connect their paths, and damaged tiles that already
    /// have a unique trace are scheduled.
    fn init_from_input(&mut self) {
        let (n, w) = (self.n, self.w);
        let len = w * w;
        // Codes. Written over whole rows, padding columns included (their codes are
        // never used), with plain slices so that the compiler can vectorize the loop.
        let tc: Vec<u8> = self.val.iter().map(|&v| TRACE_CODES[v as usize]).collect();
        let m = len - 2 * w;
        let (mid, right, down) = (&tc[w..][..m], &tc[w + 1..][..m], &tc[2 * w..][..m]);
        let (left, up) = (&tc[w - 1..][..m], &tc[..m]);
        for (k, code) in self.code[w..][..m].iter_mut().enumerate() {
            *code = mid[k]
                | ((right[k] >> 4) & 0b11)
                | (((down[k] >> 6) & 0b11) << 2)
                | ((left[k] & 0b11) << 4)
                | (((up[k] >> 2) & 0b11) << 6);
        }
        // Each link is the RIGHT or DOWN side of exactly one tile. Collect those
        // tiles without branches, then merge: "is this side FIXED?" is a coin flip.
        let mut links_right = vec![0u16; n * n];
        let mut links_down = vec![0u16; n * n];
        let (mut kr, mut kd) = (0, 0);
        // (an index loop: the iterator version clippy suggests measured ~5% slower)
        #[allow(clippy::needless_range_loop)]
        for i in 1..=n {
            for t in i * w + 1..i * w + n + 1 {
                // `0b11` never occurs, so a side is FIXED iff its high bit is set
                let c = self.code[t] as usize;
                links_right[kr] = t as u16;
                kr += (c >> 1) & 1;
                links_down[kd] = t as u16;
                kd += (c >> 3) & 1;
            }
        }
        for &t in &links_right[..kr] {
            self.merge_paths(t as usize, t as usize + 1);
        }
        for &t in &links_down[..kd] {
            self.merge_paths(t as usize, t as usize + w);
        }
        for i in 1..=n {
            for t in i * w + 1..i * w + n + 1 {
                self.try_resolve(t);
            }
        }
    }

    /// Pushes `t` if `cond`, without a branch: the slot is always written,
    /// but the queue only grows when `cond` holds.
    #[inline]
    fn push(&mut self, t: usize, cond: bool) {
        self.queue[self.tail] = t as u16;
        self.tail += cond as usize;
    }

    /// If `t` is unresolved and has a unique possible trace, sets it and schedules `t`.
    /// Written without branches: they would be mispredicted about half of the time.
    #[inline]
    fn try_resolve(&mut self, t: usize) {
        let v = REPAIRING_RULES[self.code[t] as usize];
        let resolve = (self.val[t] == b'.') & (v != b'.');
        self.val[t] = if resolve { v } else { self.val[t] };
        self.push(t, resolve);
    }

    /// Runs the avalanche until no resolved tile is left to process.
    ///
    /// The queue is FIFO on purpose: the tile we pop was pushed long ago, so
    /// consecutive iterations don't wait for each other and the CPU can overlap
    /// them. With a LIFO stack, each pop depends on the push just before
    /// (measured: about 15% slower).
    fn drain(&mut self) {
        while self.head < self.tail {
            let t = self.queue[self.head] as usize;
            self.head += 1;
            let c = self.code[t];
            let trace = TRACE_CODES[self.val[t] as usize];
            // the low bit of each FREE side (`00`): only those sides are visited
            let free = !(c | (c >> 1)) & 0b01_01_01_01;
            // decide all of them at once
            self.code[t] = c | (trace & (free * 0b11));
            let mut sides = free;
            while sides != 0 {
                let shift = sides.trailing_zeros() as usize;
                sides &= sides - 1;
                let v = (trace >> shift) & 0b11;
                let u = t.wrapping_add_signed(self.offsets[shift / 2]);
                self.code[u] |= v << ((shift + 4) & 7);
                if v == FIXED {
                    self.merge_paths(t, u);
                }
                self.try_resolve(u);
            }
        }
    }

    /// `t` and `u` are neighbours that just got connected. Their paths become one.
    #[inline]
    fn merge_paths(&mut self, t: usize, u: usize) {
        let (a, b) = (self.end[t], self.end[u]);
        self.end[a as usize] = b;
        self.end[b as usize] = a;
        if self.push_paths && self.adjacent(a, b) {
            self.paths.push((a, b));
        }
    }

    #[inline]
    fn adjacent(&self, a: u16, b: u16) -> bool {
        let d = a.abs_diff(b) as usize;
        // thanks to the padding, `d == 1` never jumps from a row end to the next row
        d == 1 || d == self.w
    }

    fn part2(&mut self) {
        // Only unresolved tiles end paths, and both ends of a path are unresolved
        for i in 1..=self.n {
            for t in i * self.w + 1..i * self.w + self.n + 1 {
                let e = self.end[t];
                if self.val[t] == b'.' && (t as u16) < e && self.adjacent(t as u16, e) {
                    self.paths.push((t as u16, e));
                }
            }
        }
        self.push_paths = true;
        while let Some((a, b)) = self.paths.pop() {
            let (a, b) = (a as usize, b as usize);
            if self.val[a] != b'.' || self.val[b] != b'.' {
                continue;
            }
            // closing the path would make a small loop: forbid the side between a and b
            let dir = self
                .offsets
                .iter()
                .position(|&o| a.wrapping_add_signed(o) == b);
            let shift = 2 * dir.unwrap();
            self.code[a] |= FORBIDDEN << shift;
            self.code[b] |= FORBIDDEN << ((shift + 4) & 7);
            self.try_resolve(a);
            self.try_resolve(b);
            self.drain();
        }
    }

    fn print_time(&self) -> u64 {
        let mut total = 0;
        for i in 0..self.n {
            let row = &self.val[(i + 1) * self.w + 1..][..self.n];
            for (j, &v) in row.iter().enumerate() {
                total += (1 + i + 1000 * j) as u64 * u64::from(BASE_TIMES[v as usize]);
            }
        }
        total
    }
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

    #[test]
    fn test_all_claude() {
        assert_eq!(solve_input_claude(TINY_EXAMPLE), (50104, 50104));
        assert_eq!(solve_input_claude(SMALL_EXAMPLE), (290521, 662985));
        assert_eq!(solve_input_claude(MEDIUM_EXAMPLE), (1853455, 2663193));
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 09", INPUT, solve_input, solve_input_claude);
    }
}
