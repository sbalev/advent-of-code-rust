//! This puzzle asks to solve a sparse system of linear equations, but only for two
//! target variables, `SHOVEL` and `X`.
//!
//! We use a peeling technique to reduce the system:
//!   * A degree-1 equation `c * V = rhs` is eliminated: `V` is fixed to `rhs / c`
//!     and substituted in the other equations.
//!   * A degree-1 variable `V`, which appears in a single equation `E`, is eliminated
//!     together with `E`. `E` is stored to be solved later, once its other variables
//!     are fixed. A variable left with no equations gets an arbitrary value.
//!
//! The stored equations are then solved in reverse order of peeling: by then, each
//! one has exactly one unknown left.
//!
//! The input is made so that peeling alone determines the values of both targets.

use std::collections::HashMap;

use crate::util::point::Point;

const INPUT: &str = include_str!("../../data/year2026/day07/input.txt");

type VarId = usize;
type EqId = usize;

#[derive(Default, Clone)]
struct Variable {
    eqs: Vec<EqId>, // can't use array here because I don't know the max degree of variables
}

impl Variable {
    fn deg(&self) -> usize {
        self.eqs.len()
    }

    /// Removes an equation id and puts the last id in its place
    fn remove_eq(&mut self, eq_id: EqId) {
        if let Some(i) = self.eqs.iter().position(|&id| id == eq_id) {
            self.eqs.swap_remove(i);
        }
    }
}

struct Equation {
    coefs: [(VarId, i32); 3], // each equation has at most 3 variables
    deg: u8,
    rhs: Point<f32>,
}

impl Equation {
    fn parse<'a>(
        desc: &'a str,
        name_map: &mut HashMap<&'a str, VarId>,
        tokens: &mut Vec<&'a str>,
    ) -> Self {
        tokens.clear();
        tokens.extend(desc.split(&[' ', ',']));
        let (vc, deg, rhs) = if tokens.len() == 5 {
            // A is at x,y
            (
                [(tokens[0], 1), ("", 0), ("", 0)],
                1,
                Point(tokens[3].parse().unwrap(), tokens[4].parse().unwrap()),
            )
        } else if tokens[4] == "from" {
            // A is x,y from B
            (
                [(tokens[0], 1), (tokens[5], -1), ("", 0)],
                2,
                Point(tokens[2].parse().unwrap(), tokens[3].parse().unwrap()),
            )
        } else {
            // A is between B and C
            (
                [(tokens[0], 2), (tokens[3], -1), (tokens[5], -1)],
                3,
                Point(0.0, 0.0),
            )
        };
        let mut coefs = [(0, 0); 3];
        for (i, &(name, coef)) in vc[..deg].iter().enumerate() {
            let next = name_map.len();
            let id = *name_map.entry(name).or_insert(next);
            coefs[i] = (id, coef);
        }
        Equation {
            coefs,
            deg: deg as u8,
            rhs,
        }
    }

    fn deg(&self) -> usize {
        self.deg as usize
    }

    fn terms(&self) -> &[(VarId, i32)] {
        &self.coefs[..self.deg()]
    }

    fn substitute(&mut self, var_id: VarId, value: Point<f32>) {
        if let Some(pos) = self.terms().iter().position(|&(id, _)| id == var_id) {
            self.substitute_pos(pos, value);
        }
    }

    /// Substitutes a variable stored at a given position.
    /// Puts the last variable in its position
    fn substitute_pos(&mut self, pos: usize, value: Point<f32>) {
        let coef = self.coefs[pos].1;
        self.coefs[pos] = self.coefs[self.deg() - 1];
        self.deg -= 1;
        self.rhs -= value * (coef as f32);
    }
}

struct Solver {
    all_vars: Vec<Variable>, // owns all variables, the other containers hold indices of this one
    all_eqs: Vec<Equation>,  // owns all equations, the other containers hold indices of this one

    deg1_vars: Vec<VarId>,
    deg1_eqs: Vec<EqId>,

    peeled_eqs: Vec<EqId>,
    fixed_vars: Vec<Option<Point<f32>>>,

    // target variables
    shovel_id: VarId,
    x_id: VarId,
}

impl Solver {
    fn parse(input: &str) -> Self {
        // Phase 1: create equations
        let mut name_map = HashMap::new();
        let mut tokens = Vec::with_capacity(6); // a line has at most 6 tokens
        let all_eqs: Vec<_> = input
            .lines()
            .map(|l| Equation::parse(l, &mut name_map, &mut tokens))
            .collect();
        // Phase 2: create the variables and link them to the equations
        let mut all_vars = vec![Variable::default(); name_map.len()];
        for (eq_id, eq) in all_eqs.iter().enumerate() {
            for &(var_id, _) in eq.terms() {
                all_vars[var_id].eqs.push(eq_id);
            }
        }
        // Phase 3: the other fields
        let deg1_vars = all_vars
            .iter()
            .enumerate()
            .filter_map(|(i, v)| (v.deg() == 1).then_some(i))
            .collect();
        let deg1_eqs = all_eqs
            .iter()
            .enumerate()
            .filter_map(|(i, e)| (e.deg() == 1).then_some(i))
            .collect();
        let peeled_eqs = Vec::with_capacity(all_eqs.len());
        let fixed_vars = vec![None; all_vars.len()];
        let shovel_id = name_map["SHOVEL"];
        let x_id = name_map["X"];

        Self {
            all_vars,
            all_eqs,
            deg1_vars,
            deg1_eqs,
            peeled_eqs,
            fixed_vars,
            shovel_id,
            x_id,
        }
    }

    fn peel(&mut self) {
        // peel_var() only runs when deg1_eqs is empty
        loop {
            if let Some(eq_id) = self.deg1_eqs.pop() {
                self.peel_eq(eq_id);
            } else if let Some(var_id) = self.deg1_vars.pop() {
                self.peel_var(var_id);
            } else {
                break;
            }
        }
    }

    /// Peel equation of the form eq: c * X = rhs
    /// X = rhs / c becomes fixed
    /// Substitute X in all equations it participates in
    fn peel_eq(&mut self, eq_id: EqId) {
        let eq = &self.all_eqs[eq_id];
        // The degree of an equation can become 0 after it is pushed
        if eq.deg() == 0 {
            return;
        }
        let (x_id, c) = eq.coefs[0];
        let value = eq.rhs / (c as f32);
        self.fixed_vars[x_id] = Some(value);

        // substitute the variable in all equations it participates in
        for &e_id in &self.all_vars[x_id].eqs {
            let e = &mut self.all_eqs[e_id];
            e.substitute(x_id, value);
            // the degree of e is one less now
            if e.deg() == 1 {
                self.deg1_eqs.push(e_id);
            }
        }
        self.all_vars[x_id].eqs.clear();
    }

    /// A variable X that participates in a single equation E
    /// Its value can always be fixed so that E is satisfied
    /// We can detach the variables that participate in E
    /// and save E in peeled_eqs, so that we can fix X
    /// when the other variables of E are fixed
    fn peel_var(&mut self, x_id: VarId) {
        let x = &self.all_vars[x_id];
        // The degree of a variable can become 0 after it is pushed
        if x.deg() == 0 {
            return;
        }
        let e_id = x.eqs[0];
        self.peeled_eqs.push(e_id);
        let e = &self.all_eqs[e_id];
        for &(y_id, _) in e.terms() {
            let y = &mut self.all_vars[y_id];
            y.remove_eq(e_id);
            if y.deg() == 1 {
                self.deg1_vars.push(y_id);
            } else if y.deg() == 0 && y_id != x_id {
                // Y does not appear in any equation left,
                // but it can appear in already peeled equations.
                // Give it an arbitrary value, so that the peeled equations can be solved later.
                self.fixed_vars[y_id] = Some(Point(0.0, 0.0));
            }
        }
    }

    fn back_propagation(&mut self) {
        for &eq_id in self.peeled_eqs.iter().rev() {
            let eq = &mut self.all_eqs[eq_id];
            let mut i = 0;
            while i < eq.deg() {
                let (x_id, _) = eq.coefs[i];
                if let Some(value) = self.fixed_vars[x_id] {
                    eq.substitute_pos(i, value);
                } else {
                    i += 1;
                }
            }
            // deg > 1 can happen if peeling left an unsolved core and this equation
            // depends on it; such equations are irrelevant as long as the
            // queried variables don't depend on them
            if eq.deg() == 1 {
                let (x_id, c) = eq.coefs[0];
                let value = eq.rhs / (c as f32);
                self.fixed_vars[x_id] = Some(value);
            }
        }
    }
}

pub fn solve() -> (String, String) {
    solve_input(INPUT)
}

pub fn solve_input(input: &str) -> (String, String) {
    let mut s = Solver::parse(input);
    s.peel();
    s.back_propagation();
    let fmt = |p: Point<f32>| format!("{},{}", p.0.round() as i32, p.1.round() as i32);
    let part1 = fmt(s.fixed_vars[s.shovel_id].unwrap());
    let part2 = fmt(s.fixed_vars[s.x_id].unwrap());
    (part1, part2)
}

/// Same peeling algorithm as `solve_input`, made faster by:
/// - a single-pass byte parser instead of `lines` / `split` / `str::parse`,
/// - names packed into a `u64` (5 bits per letter) and mapped to dense ids by a small
///   open-addressing hash table with a multiplicative hash, instead of SipHash on `&str`,
/// - variable -> equations links stored in one flat array (compressed sparse rows):
///   variable `v` owns `adj[start[v]..start[v] + deg[v]]`, so there is one allocation
///   for all variables instead of one `Vec` each,
/// - `f64` arithmetic, which keeps every value exact (see the precision discussion).
///
/// Assumes names of at most 12 uppercase letters and the three line shapes of the puzzle
/// (optional `\r`, optional final newline). A repeated name on one line is handled.
pub fn solve_input_claude(input: &str) -> (String, String) {
    let [shovel, x] = claude_impl(input);
    let fmt = |p: Point<f64>| format!("{},{}", p.0.round() as i64, p.1.round() as i64);
    (fmt(shovel), fmt(x))
}

/// Packs a name into a `u64`: letters are 1..=26, so a key is never 0 and
/// leading `A`s are not lost.
fn claude_key(name: &[u8]) -> u64 {
    debug_assert!(name.len() <= 12 && name.iter().all(u8::is_ascii_uppercase));
    name.iter().fold(0, |k, &c| (k << 5) | (c - b'A' + 1) as u64)
}

/// Open-addressing hash table, packed name -> dense id. Key 0 marks an empty slot.
struct NameTable {
    slots: Vec<(u64, u32)>,
    shift: u32,
    count: u32,
}

impl NameTable {
    /// `max_names` must be an upper bound: the table does not grow.
    fn new(max_names: usize) -> Self {
        let len = (2 * max_names).next_power_of_two().max(16);
        NameTable {
            slots: vec![(0, 0); len],
            shift: 64 - len.trailing_zeros(),
            count: 0,
        }
    }

    fn slot(&self, key: u64) -> usize {
        let mask = self.slots.len() - 1;
        let mut i = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> self.shift) as usize;
        while self.slots[i].0 != 0 && self.slots[i].0 != key {
            i = (i + 1) & mask;
        }
        i
    }

    /// Id of `key`, given the next free id if the key is new.
    fn id(&mut self, key: u64) -> u32 {
        let i = self.slot(key);
        if self.slots[i].0 == 0 {
            self.slots[i] = (key, self.count);
            self.count += 1;
        }
        self.slots[i].1
    }

    fn get(&self, key: u64) -> Option<u32> {
        let (k, id) = self.slots[self.slot(key)];
        (k != 0).then_some(id)
    }
}

/// An equation `sum(coefs[k] * vars[k]) = rhs` with at most 3 terms; 32 bytes.
#[derive(Clone, Copy)]
struct FastEq {
    vars: [u32; 3],
    coefs: [i8; 3],
    deg: u8,
    rhs: Point<f64>,
}

impl FastEq {
    fn new(rhs: Point<f64>) -> Self {
        FastEq { vars: [0; 3], coefs: [0; 3], deg: 0, rhs }
    }

    fn terms(&self) -> &[u32] {
        &self.vars[..self.deg as usize]
    }

    /// Adds `c * v`, merging with an existing term for `v`.
    fn push(&mut self, v: u32, c: i8) {
        match self.terms().iter().position(|&w| w == v) {
            Some(k) => {
                self.coefs[k] += c;
                if self.coefs[k] == 0 {
                    self.remove_at(k, Point(0.0, 0.0));
                }
            }
            None => {
                let d = self.deg as usize;
                (self.vars[d], self.coefs[d]) = (v, c);
                self.deg += 1;
            }
        }
    }

    /// Substitutes `value` for the term at position `k`; the last term takes its place.
    fn remove_at(&mut self, k: usize, value: Point<f64>) {
        self.rhs -= value * self.coefs[k] as f64;
        let last = self.deg as usize - 1;
        self.vars[k] = self.vars[last];
        self.coefs[k] = self.coefs[last];
        self.deg -= 1;
    }

    /// Value of the only variable of a degree-1 equation.
    fn solution(&self) -> Point<f64> {
        self.rhs / self.coefs[0] as f64
    }
}

fn claude_name(b: &[u8], i: &mut usize) -> u64 {
    let s = *i;
    while *i < b.len() && b[*i].is_ascii_uppercase() {
        *i += 1;
    }
    claude_key(&b[s..*i])
}

fn claude_int(b: &[u8], i: &mut usize) -> f64 {
    let neg = b[*i] == b'-';
    if matches!(b[*i], b'-' | b'+') {
        *i += 1;
    }
    let mut n = 0i64;
    while *i < b.len() && b[*i].is_ascii_digit() {
        n = 10 * n + (b[*i] - b'0') as i64;
        *i += 1;
    }
    (if neg { -n } else { n }) as f64
}

fn claude_impl(input: &str) -> [Point<f64>; 2] {
    let b = input.as_bytes();

    // ---- parsing: one pass over the bytes ----
    let max_lines = b.iter().filter(|&&c| c == b'\n').count() + 1;
    let mut names = NameTable::new(3 * max_lines);
    let mut eqs: Vec<FastEq> = Vec::with_capacity(max_lines);
    let mut i = 0;
    while i < b.len() {
        let a = names.id(claude_name(b, &mut i));
        i += " is ".len();
        let eq = match b[i] {
            b'a' => {
                // A is at x,y
                i += "at ".len();
                let x = claude_int(b, &mut i);
                i += 1; // ','
                let mut eq = FastEq::new(Point(x, claude_int(b, &mut i)));
                eq.push(a, 1);
                eq
            }
            b'b' => {
                // A is between B and C
                i += "between ".len();
                let v = names.id(claude_name(b, &mut i));
                i += " and ".len();
                let w = names.id(claude_name(b, &mut i));
                let mut eq = FastEq::new(Point(0.0, 0.0));
                eq.push(a, 2);
                eq.push(v, -1);
                eq.push(w, -1);
                eq
            }
            _ => {
                // A is dx,dy from B
                let dx = claude_int(b, &mut i);
                i += 1; // ','
                let dy = claude_int(b, &mut i);
                i += " from ".len();
                let v = names.id(claude_name(b, &mut i));
                let mut eq = FastEq::new(Point(dx, dy));
                eq.push(a, 1);
                eq.push(v, -1);
                eq
            }
        };
        eqs.push(eq);
        // skip an optional '\r' and the '\n'
        while i < b.len() && b[i] != b'\n' {
            i += 1;
        }
        i += 1;
    }

    // ---- variable -> equations links, in compressed sparse rows ----
    let n = names.count as usize;
    let mut deg = vec![0u32; n];
    for eq in &eqs {
        for &v in eq.terms() {
            deg[v as usize] += 1;
        }
    }
    let mut start = Vec::with_capacity(n);
    let mut total = 0;
    for d in &mut deg {
        start.push(total);
        total += *d;
        *d = 0; // reused as a fill counter, ends up equal to the degree again
    }
    let mut adj = vec![0u32; total as usize];
    for (e, eq) in eqs.iter().enumerate() {
        for &v in eq.terms() {
            let v = v as usize;
            adj[(start[v] + deg[v]) as usize] = e as u32;
            deg[v] += 1;
        }
    }

    // ---- peeling, as in `Solver::peel` ----
    let mut deg1_eqs: Vec<u32> = (0..eqs.len() as u32)
        .filter(|&e| eqs[e as usize].deg == 1)
        .collect();
    let mut deg1_vars: Vec<u32> = (0..n as u32).filter(|&v| deg[v as usize] == 1).collect();
    let mut peeled: Vec<u32> = Vec::with_capacity(eqs.len());
    let mut fixed = vec![false; n];
    let mut value = vec![Point(0.0, 0.0); n];

    loop {
        if let Some(e) = deg1_eqs.pop() {
            // degree-1 equation: fix its variable and substitute it everywhere
            let eq = &eqs[e as usize];
            if eq.deg == 0 {
                continue; // stale entry
            }
            let v = eq.vars[0] as usize;
            let val = eq.solution();
            fixed[v] = true;
            value[v] = val;
            let s = start[v] as usize;
            for &f in &adj[s..s + deg[v] as usize] {
                let eq = &mut eqs[f as usize];
                let k = eq.terms().iter().position(|&w| w as usize == v).unwrap();
                eq.remove_at(k, val);
                if eq.deg == 1 {
                    deg1_eqs.push(f);
                }
            }
            deg[v] = 0;
        } else if let Some(v) = deg1_vars.pop() {
            // degree-1 variable: detach its only equation, solve it later
            let v = v as usize;
            if deg[v] == 0 {
                continue; // stale entry
            }
            let e = adj[start[v] as usize];
            peeled.push(e);
            for &w in eqs[e as usize].terms() {
                let w = w as usize;
                let s = start[w] as usize;
                let row = &mut adj[s..s + deg[w] as usize];
                let k = row.iter().position(|&f| f == e).unwrap();
                row.swap(k, row.len() - 1);
                deg[w] -= 1;
                if deg[w] == 1 {
                    deg1_vars.push(w as u32);
                } else if deg[w] == 0 && w != v {
                    // in no equation left: any value works
                    fixed[w] = true;
                }
            }
        } else {
            break;
        }
    }

    // ---- back-propagation, in reverse order of peeling ----
    for &e in peeled.iter().rev() {
        let eq = &mut eqs[e as usize];
        let mut k = 0;
        while k < eq.deg as usize {
            let v = eq.vars[k] as usize;
            if fixed[v] {
                eq.remove_at(k, value[v]);
            } else {
                k += 1;
            }
        }
        if eq.deg == 1 {
            let v = eq.vars[0] as usize;
            fixed[v] = true;
            value[v] = eq.solution();
        }
    }

    [b"SHOVEL".as_slice(), b"X"].map(|name| {
        let v = names.get(claude_key(name)).expect("target not in input") as usize;
        assert!(fixed[v], "target not determined by peeling");
        value[v]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        let example = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is at 42,42
";
        assert_eq!(
            solve_input(example),
            (String::from("10185,13797"), String::from("42,42"))
        )
    }

    #[test]
    fn test_claude() {
        let example = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\n\
                       E is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\n\
                       F is at 9960,13817\nD is between E and B\nX is at 42,42\n";
        let expected = (String::from("10185,13797"), String::from("42,42"));
        assert_eq!(solve_input_claude(example), expected);
        // no final newline, Windows line endings
        let crlf = example.trim_end().replace('\n', "\r\n");
        assert_eq!(solve_input_claude(&crlf), expected);
        // a name starting with A must not collide with a shorter one
        assert_ne!(claude_key(b"B"), claude_key(b"AB"));
        assert_eq!(solve_input(INPUT), solve_input_claude(INPUT));
    }

    #[test]
    #[ignore] // timing only: cargo test --release timing_claude -- --ignored --nocapture
    fn timing_claude() {
        use std::hint::black_box;
        use std::time::Instant;
        const N: u32 = 2000;
        let t = Instant::now();
        for _ in 0..N {
            black_box(solve_input(black_box(INPUT)));
        }
        let mine = t.elapsed() / N;
        let t = Instant::now();
        for _ in 0..N {
            black_box(solve_input_claude(black_box(INPUT)));
        }
        println!("solve_input: {mine:?}, solve_input_claude: {:?}", t.elapsed() / N);
    }
}
