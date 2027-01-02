//! We make several assumptions about the input:
//!   * Each grid consists of several rooms separated by vertical walls
//!   * Each room contains one robot and one shelter
//!   * The robot is always at the upper left corner and the shelter is at the lower right corner of the room
//!   * The number of free cells in each room is small enough (see below)
//!
//! Each room is represented as a `Maze` where the free cells have consecutive ids. The neighbors of a cell
//! are stored in an array as `[right_nbr, down_nbr, left_nbr, up_nbr]` and if there is a wall in some
//! direction, the neighbor is replaced by the id of the cell.
//!
//! Part 1 is a simple BFS for each maze, but starting from the shelter, so that at the end we have
//! the distances between each cell and the shelter.
//!
//! For part 2 we use an A* search. The state of the system (the positions of all robots) is packed
//! in a single `u64` (the `State` type). This only works if
//! ```text
//! max(number of bits needed to store the biggest id of a maze) * (number of mazes) <= 64
//! ```
//!
//! The heuristic for A* is `max(distance from a robot to its shelter)` over all robots.
//!
//! Since the range of possible distances is small, we use a bucket queue instead of a classical
//! min heap to store the f-scores and to extract the state with the lowest f-score.
//!
//! When the range of possible states is small (up to about 8 million), we use a `Vec` to store
//! the g-scores. Over this threshold, we fall back to a `HashMap`.
//!
//! When possible, we reuse buffers between the blocks in order to minimize the allocations.

use std::collections::{hash_map::Entry, HashMap};

use crate::util::{
    itrig::{icos, isin},
    BucketQueue,
};

pub const TITLE: &str = "Icy Expanse";
const INPUT: &str = include_str!("../../data/year2026/day10/input.txt");

const WALL: u16 = u16::MAX;
const INF_DIST: u16 = u16::MAX;

type State = u64;

struct Maze {
    adj: Vec<[u16; 4]>,
    shelter_dist: Vec<u16>,
}

impl Maze {
    fn parse(grid: &[&[u8]]) -> Vec<Self> {
        let n = grid.len() - 2;
        let cols = grid[0].len();
        let maze_count = (cols - 1) / (n + 1);
        let mut mazes = Vec::with_capacity(maze_count);

        let mut cell_ids = vec![vec![WALL; n + 2]; n + 2];
        for m in 0..maze_count {
            let mut cell_count = 0;
            let j_shift = m * (n + 1);
            // first pass: fill the ids
            for i in 1..=n {
                for j in 1..=n {
                    cell_ids[i][j] = if grid[i][j_shift + j] != b'#' {
                        cell_count += 1;
                        cell_count - 1
                    } else {
                        WALL
                    }
                }
            }
            // second pass: build adjacency lists
            let mut adj = vec![[0; 4]; cell_count as usize];
            for i in 1..=n {
                for j in 1..=n {
                    let id = cell_ids[i][j];
                    if id != WALL {
                        for dir in 0..4 {
                            let i_nbr = i.wrapping_add_signed(isin(dir) as isize);
                            let j_nbr = j.wrapping_add_signed(icos(dir) as isize);
                            let nbr_id = cell_ids[i_nbr][j_nbr];
                            adj[id as usize][dir as usize] =
                                if nbr_id != WALL { nbr_id } else { id };
                        }
                    }
                }
            }
            mazes.push(Self {
                adj,
                shelter_dist: vec![INF_DIST; cell_count as usize],
            });
        }
        mazes
    }

    fn bfs(&mut self, queue: &mut Vec<usize>) {
        let n = self.adj.len();
        let shelter = n - 1;
        queue.clear();
        queue.push(shelter);
        self.shelter_dist[shelter] = 0;
        let mut head = 0;
        while head < queue.len() {
            let u = queue[head];
            head += 1;
            let d = self.shelter_dist[u];
            for &v in &self.adj[u] {
                let v = v as usize;
                if self.shelter_dist[v] == INF_DIST {
                    self.shelter_dist[v] = d + 1;
                    queue.push(v);
                }
            }
        }
    }
}

/// Storage for the g-scores.
///
/// We use `Vec<u16>` for small state spaces and `HashMap<State, u16>` for bigger ones.
trait GScores {
    fn get_g(&self, s: State) -> Option<usize>;
    fn set_g(&mut self, s: State, g: usize);
    /// Replaces the current g-score only if the new g-score is better.
    /// Returns `true` if there was an improvement.
    fn improve_g(&mut self, s: State, g: usize) -> bool;
}

impl GScores for HashMap<State, u16> {
    fn get_g(&self, s: State) -> Option<usize> {
        self.get(&s).copied().map(usize::from)
    }

    fn set_g(&mut self, s: State, g: usize) {
        self.insert(s, g as u16);
    }

    fn improve_g(&mut self, s: State, g: usize) -> bool {
        let g = g as u16;
        match self.entry(s) {
            Entry::Occupied(mut e) if g < *e.get() => {
                e.insert(g);
                true
            }
            Entry::Occupied(_) => false,
            Entry::Vacant(e) => {
                e.insert(g);
                true
            }
        }
    }
}

/// Uses 0 as not seen, so the table can be created with `vec![0; ...]`,
/// which gets zeroed memory from the allocator cheaply. Stores `g + 1`.
impl GScores for Vec<u16> {
    fn get_g(&self, s: State) -> Option<usize> {
        (self[s as usize] as usize).checked_sub(1)
    }

    fn set_g(&mut self, s: State, g: usize) {
        self[s as usize] = (g + 1) as u16
    }

    fn improve_g(&mut self, s: State, g: usize) -> bool {
        let g = g as u16;
        let slot = &mut self[s as usize];
        let better = g < slot.wrapping_sub(1);
        if better {
            *slot = g + 1;
        }
        better
    }
}

struct MazeSystem {
    mazes: Vec<Maze>,
    bits_per_maze: u32,
}

impl MazeSystem {
    fn parse(grid: &[&[u8]]) -> Self {
        let mazes = Maze::parse(grid);
        let max_id = mazes.iter().map(|m| m.adj.len() - 1).max().unwrap();
        let bits_per_maze = max_id.ilog2() + 1;
        // check that a state fits
        debug_assert!(bits_per_maze * mazes.len() as u32 <= State::BITS);
        Self {
            mazes,
            bits_per_maze,
        }
    }

    fn bfs(&mut self, queue: &mut Vec<usize>) -> u64 {
        for m in &mut self.mazes {
            m.bfs(queue);
        }
        self.mazes.iter().map(|m| m.shelter_dist[0] as u64).sum()
    }

    /// A* search from the start state to the goal state.
    ///
    /// Clears `open` by itself, but expects a clean `g_scores` storage.
    fn a_star<G: GScores>(&self, open: &mut BucketQueue<(State, usize)>, g_scores: &mut G) -> u64 {
        open.clear();
        open.push((0, 0), self.h_score(0) as usize);
        g_scores.set_g(0, 0);
        let goal = self.goal_state();
        while let Some(((current, g), _)) = open.pop() {
            if g > g_scores.get_g(current).unwrap() {
                continue; // outdated entry
            }
            if current == goal {
                return g as u64;
            }
            let g_new = g + 1;
            for nbr in self.nbr_states(current) {
                if g_scores.improve_g(nbr, g_new) {
                    // better path to neighbor found
                    open.push((nbr, g_new), g_new + self.h_score(nbr) as usize);
                }
            }
        }
        unreachable!()
    }

    /// Returns the largest distance from a robot to its shelter, over all robots.
    fn h_score(&self, state: State) -> u16 {
        let mask = (1 << self.bits_per_maze) - 1;
        self.mazes
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let shift = i as u32 * self.bits_per_maze;
                let id = ((state >> shift) & mask) as usize;
                m.shelter_dist[id]
            })
            .max()
            .unwrap()
    }

    /// Returns the four neighbor states of a given state.
    ///
    /// Each neighbor corresponds to a simultaneous move of all robots in one direction.
    fn nbr_states(&self, state: State) -> [State; 4] {
        let mask = (1 << self.bits_per_maze) - 1;
        let mut nbrs = [0; 4];
        for (i, m) in self.mazes.iter().enumerate() {
            let shift = i as u32 * self.bits_per_maze;
            let id = ((state >> shift) & mask) as usize;
            for (nbr, &next) in nbrs.iter_mut().zip(&m.adj[id]) {
                *nbr |= (next as State) << shift;
            }
        }
        nbrs
    }

    /// Returns the state where all robots are in their shelters.
    ///
    /// As the shelters have the biggest id in each maze, the goal state combines the max ids.
    fn goal_state(&self) -> State {
        self.mazes.iter().rev().fold(0, |goal, m| {
            (goal << self.bits_per_maze) | (m.adj.len() - 1) as State
        })
    }
}

pub fn solve() -> (u64, u64) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (u64, u64) {
    let mut part1 = 1;
    let mut part2 = 1;
    let mut grid = Vec::new();
    let mut queue = Vec::new();
    let mut open = BucketQueue::new();
    let mut g_scores_hash = HashMap::new();

    for block in input.split("\n\n") {
        grid.clear();
        grid.extend(block.lines().map(str::as_bytes));
        let mut system = MazeSystem::parse(&grid);
        part1 *= system.bfs(&mut queue);
        let states = system.goal_state() + 1;
        if states <= 1 << 23 {
            // We can't reuse this storage, because zeroing it
            // would be more expensive than allocating a new one
            let mut g_scores_vec = vec![0; states as usize];
            part2 *= system.a_star(&mut open, &mut g_scores_vec);
        } else {
            g_scores_hash.clear();
            part2 *= system.a_star(&mut open, &mut g_scores_hash);
        }
    }
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";
    #[test]
    fn test_input_structure() {
        for block in EXAMPLE.split("\n\n") {
            let grid: Vec<_> = block.lines().map(|l| l.as_bytes()).collect();
            let n = grid.len() - 2;
            let c = grid[0].len();
            assert_eq!((c - 1) % (n + 1), 0);
            let r = (c - 1) / (n + 1);

            let mut empty_counts = vec![0; r];
            for line in grid.iter().skip(1).take(n) {
                for (k, count) in empty_counts.iter_mut().enumerate() {
                    let start = 1 + (n + 1) * k;
                    *count += line[start..start + n]
                        .iter()
                        .filter(|&&b| b != b'#')
                        .count();
                }
            }
            let cnt = empty_counts[0];
            for x in empty_counts {
                assert_eq!(x, cnt);
            }
            let needed_bits = (cnt.ilog2() + 1) * (r as u32);
            assert!(needed_bits <= 64);
        }
    }

    #[test]
    fn test_all() {
        assert_eq!(solve_input(EXAMPLE), (48384, 21 * 16 * 34));
    }
}
