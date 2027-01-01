use std::collections::HashMap;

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

    fn a_star(
        &self,
        open: &mut BucketQueue<(State, usize)>,
        g_scores: &mut HashMap<State, usize>,
    ) -> u64 {
        open.clear();
        open.push((0, 0), self.h_score(0) as usize);
        g_scores.clear();
        g_scores.insert(0, 0);
        let goal = self.goal_state();
        while let Some(((current, g), _)) = open.pop() {
            if g > g_scores[&current] {
                continue; // outdated entry
            }
            if current == goal {
                return g as u64;
            }
            let g_new = g + 1;
            for nbr in self.nbr_states(current) {
                //let &g_nbr = g_scores.get(&nbr).unwrap_or(&(INF_DIST as usize));
                if g_scores.get(&nbr).is_none_or(|&g_old| g_new < g_old) {
                    // better path to neighbor found
                    g_scores.insert(nbr, g_new);
                    open.push((nbr, g_new), g_new + self.h_score(nbr) as usize);
                }
            }
        }
        unreachable!()
    }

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
    let mut g_scores = HashMap::new();
    for block in input.split("\n\n") {
        grid.clear();
        grid.extend(block.lines().map(str::as_bytes));
        let mut system = MazeSystem::parse(&grid);
        part1 *= system.bfs(&mut queue);
        part2 *= system.a_star(&mut open, &mut g_scores);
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
