use crate::util::point::Point;

pub const TITLE: &str = "Obscured Airfield";
const INPUT: &str = include_str!("../../data/year2026/day06/input.txt");

#[derive(Default, Clone, Copy, Debug)]
struct Vertex {
    deg: usize,
    nbr: [usize; 4],
}

impl Vertex {
    fn add_nbr(&mut self, v: usize) {
        self.nbr[self.deg] = v;
        self.deg += 1;
    }

    fn find_nbr(&self, f: impl Fn(usize) -> bool) -> Option<usize> {
        self.nbr[..self.deg].iter().copied().find(|&v| f(v))
    }
}

pub fn solve() -> (usize, String) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (usize, String) {
    let graph = parse(input);
    let grid = make_grid(&graph);
    let n = grid.len();
    let t = part2(&grid, 2026, Point(47, 30), Point(29, 59));
    (grid[n / 2][n / 2], format!("{},{}", t.0, t.1))
}

fn parse(input: &str) -> Vec<Vertex> {
    let mut graph = Vec::with_capacity(2027);
    for line in input.lines() {
        let (u, rest) = line.split_once('-').unwrap();
        let u = u.parse().unwrap();
        for v in rest.split(',') {
            let v = v.parse().unwrap();
            get_vertex(&mut graph, u).add_nbr(v);
            get_vertex(&mut graph, v).add_nbr(u);
        }
    }
    graph
}

fn get_vertex(graph: &mut Vec<Vertex>, v: usize) -> &mut Vertex {
    if graph.len() <= v {
        graph.resize(v + 1, Vertex::default());
    }
    &mut graph[v]
}

fn make_grid(graph: &[Vertex]) -> Vec<Vec<usize>> {
    let n = graph.iter().filter(|v| v.deg > 0).count().isqrt(); // the size of the grid
    let mut grid = vec![vec![0; n]; n];
    let mut seen = vec![false; graph.len()];

    // filling the grid from top to bottom and from left to right

    // find a vertex with degree 2 and put it on the upper left corner
    grid[0][0] = graph.iter().position(|v| v.deg == 2).unwrap();
    seen[grid[0][0]] = true;
    // for the first row, find unseen neighbor of degree 3 (or 2 for the last) of the vertex to the left
    for j in 1..n {
        grid[0][j] = graph[grid[0][j - 1]]
            .find_nbr(|v| !seen[v] && graph[v].deg <= 3)
            .unwrap();
        seen[grid[0][j]] = true;
    }
    // for the remaining rows, find unseen neighbor of the vertex above
    for i in 1..n {
        for j in 0..n {
            grid[i][j] = graph[grid[i - 1][j]].find_nbr(|v| !seen[v]).unwrap();
            seen[grid[i][j]] = true;
        }
    }
    grid
}

fn part2(grid: &[Vec<usize>], target: usize, new1: Point<i32>, new2: Point<i32>) -> Point<i32> {
    // Find the coordinates of vertices 1, 2 and target
    let (mut old1, mut old2, mut t) = (Point::default(), Point::default(), Point::default());
    for (i, row) in grid.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            let p = Point(i as i32, j as i32);
            if v == 1 {
                old1 = p;
            } else if v == 2 {
                old2 = p;
            }
            if grid[i][j] == target {
                t = p;
            }
        }
    }
    let mut t_rel = t - old1; // target relative to vertex 1, old grid
    let mut d = old1 - old2;
    // Part 2 gives 3 points, which completely determine the coordinates of the grid
    // But two points are sufficient if they are not on the same row, the same column or the same diagonal
    debug_assert!(d.0 != 0 && d.1 != 0 && d.0.abs() != d.1.abs());
    let nd = new1 - new2;
    for _ in 0..2 {
        for _ in 0..4 {
            if d == nd {
                return new1 + t_rel;
            }
            d.rot();
            t_rel.rot();
        }
        d.flip0();
        t_rel.flip0();
    }
    unreachable!("no transformation maps d to nd")
}

fn diff(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0 - b.0, a.1 - b.1)
}

/// Same algorithm as `solve_input`, made faster by:
/// - a single-pass byte parser instead of `lines` / `split` / `str::parse`,
/// - compact adjacency lists (`u32` ids, `u8` degrees) in two flat `Vec`s
///   that grow by powers of two in a `#[cold]` function, outside the hot loop,
/// - a flat `n * n` grid that also records where 1, 2 and the target land,
///   so there is no second scan, and filling stops as soon as the centre
///   and those three vertices are placed.
///
/// Assumes only that lines look like `u-v,w,...` (optional `\r`, optional final newline).
pub fn solve_input_claude(input: &str) -> (usize, String) {
    let (centre, (ti, tj)) = claude_impl(input, 2026, (47, 30), (29, 59));
    (centre, format!("{ti},{tj}"))
}

fn claude_impl(
    input: &str,
    target: usize,
    new1: (i32, i32),
    new2: (i32, i32),
) -> (usize, (i32, i32)) {
    // ---- parsing ----
    // Growing the arrays is rare, so it lives in a separate cold function:
    // keeping it out of the hot loop made parsing 3x faster.
    #[cold]
    #[inline(never)]
    fn grow(deg: &mut Vec<u8>, nbr: &mut Vec<[u32; 4]>, max_id: usize) {
        let len = (max_id + 1).next_power_of_two();
        deg.resize(len, 0);
        nbr.resize(len, [0; 4]);
    }

    fn link(deg: &mut Vec<u8>, nbr: &mut Vec<[u32; 4]>, u: usize, v: usize) {
        let m = u.max(v);
        if m >= deg.len() {
            grow(deg, nbr, m);
        }
        nbr[u][deg[u] as usize] = v as u32;
        deg[u] += 1;
        nbr[v][deg[v] as usize] = u as u32;
        deg[v] += 1;
    }

    let mut deg: Vec<u8> = Vec::new();
    let mut nbr: Vec<[u32; 4]> = Vec::new();
    let (mut u, mut x) = (0, 0);
    for &b in input.as_bytes() {
        match b {
            b'0'..=b'9' => x = 10 * x + (b - b'0') as usize,
            b'-' => {
                u = x;
                x = 0;
            }
            b',' | b'\n' => {
                link(&mut deg, &mut nbr, u, x);
                x = 0;
            }
            _ => {} // '\r'
        }
    }
    if !input.ends_with('\n') && !input.is_empty() {
        link(&mut deg, &mut nbr, u, x);
    }
    let vertex_count = deg.iter().filter(|&&d| d > 0).count();

    // ---- grid, filled cell by cell in reading order ----
    fn unseen_nbr(nbr: &[[u32; 4]], deg: &[u8], seen: &[bool], a: usize, max_deg: u8) -> usize {
        nbr[a][..deg[a] as usize]
            .iter()
            .map(|&v| v as usize)
            .find(|&v| !seen[v] && deg[v] <= max_deg)
            .unwrap()
    }

    let n = usize::isqrt(vertex_count);
    let centre = (n / 2) * n + n / 2;
    let mut grid = vec![0; n * n];
    let mut seen = vec![false; deg.len()];
    let wanted = [1, 2, target];
    let mut found = [None; 3];

    for k in 0..n * n {
        let v = if k == 0 {
            deg.iter().position(|&d| d == 2).unwrap()
        } else if k < n {
            unseen_nbr(&nbr, &deg, &seen, grid[k - 1], 3)
        } else {
            unseen_nbr(&nbr, &deg, &seen, grid[k - n], 4)
        };
        grid[k] = v;
        seen[v] = true;
        for (w, f) in wanted.iter().zip(&mut found) {
            if v == *w {
                *f = Some(k);
            }
        }
        if k >= centre && found.iter().all(Option::is_some) {
            break;
        }
    }

    // ---- part 2: same change of coordinates as `part2` ----
    let [old1, old2, t] = found.map(|f| {
        let k = f.unwrap();
        ((k / n) as i32, (k % n) as i32)
    });
    let mut t_rel = diff(t, old1);
    let mut d = diff(old1, old2);
    let nd = diff(new1, new2);
    if d.0.abs() != nd.0.abs() {
        d = (d.1, d.0);
        t_rel = (t_rel.1, t_rel.0);
    }
    let s = (d.0 / nd.0, d.1 / nd.1);
    (
        grid[centre],
        (new1.0 + s.0 * t_rel.0, new1.1 + s.1 * t_rel.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all() {
        let example = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        let graph = parse(example);
        let deg: Vec<_> = graph.iter().map(|v| v.deg).collect();
        assert_eq!(deg, [0, 3, 2, 2, 2, 3, 4, 2, 3, 3]);

        let grid = make_grid(&graph);
        let n = grid.len();
        assert_eq!(n, 3);
        assert_eq!(grid[1][1], 6);
        assert_eq!(part2(&grid, 7, Point(11, 20), Point(10, 22)), Point(12, 22));
        assert_eq!(part2(&grid, 7, Point(11, 20), Point(10, 18)), Point(12, 18));
    }

    #[test]
    fn test_claude() {
        let example = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        assert_eq!(claude_impl(example, 7, (11, 20), (10, 22)), (6, (12, 22)));
        assert_eq!(claude_impl(example, 7, (11, 20), (10, 18)), (6, (12, 18)));
        // no final newline, Windows line endings
        let crlf = example.trim_end().replace('\n', "\r\n");
        assert_eq!(claude_impl(&crlf, 7, (11, 20), (10, 22)), (6, (12, 22)));
        assert_eq!(solve_input(INPUT), solve_input_claude(INPUT));
    }

    #[test]
    #[ignore] // timing only, see crate::util::timing
    fn timing() {
        crate::util::timing::compare("2026 day 06", INPUT, solve_input, solve_input_claude);
    }
}
