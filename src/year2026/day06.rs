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
    let (ti, tj) = part2(&grid, 2026, (47, 30), (29, 59));
    (grid[n / 2][n / 2], format!("{ti},{tj}"))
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

fn part2(grid: &[Vec<usize>], target: usize, new1: (i32, i32), new2: (i32, i32)) -> (i32, i32) {
    // Find the coordinates of vertices 1, 2 and target
    let (mut old1, mut old2, mut t) = ((0, 0), (0, 0), (0, 0));
    for (i, row) in grid.iter().enumerate() {
        for (j, &v) in row.iter().enumerate() {
            let p = (i as i32, j as i32);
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
    let mut t_rel = diff(t, old1); // target relative to vertex 1, old grid
    let mut d = diff(old1, old2);
    // Part 2 gives 3 points, which completely determine the coordinates of the grid
    // But two points are sufficient if they are not on the same row, the same column or the same diagonal
    debug_assert!(d.0 != 0 && d.1 != 0 && d.0.abs() != d.1.abs());
    let nd = diff(new1, new2);
    if d.0.abs() != nd.0.abs() {
        // axes are swapped
        d = (d.1, d.0);
        t_rel = (t_rel.1, t_rel.0);
    }
    // d and nd now differ only by sign on each axis
    let s = (d.0 / nd.0, d.1 / nd.1);
    (new1.0 + s.0 * t_rel.0, new1.1 + s.1 * t_rel.1)
}

fn diff(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0 - b.0, a.1 - b.1)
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
        assert_eq!(part2(&grid, 7, (11, 20), (10, 22)), (12, 22));
        assert_eq!(part2(&grid, 7, (11, 20), (10, 18)), (12, 18));
    }
}
