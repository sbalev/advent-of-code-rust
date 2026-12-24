use std::collections::{HashMap, HashSet};

use crate::util::point::Point;

const INPUT: &str = include_str!("../../data/year2026/day07/input.txt");

type VarId = usize;
type EqId = usize;

// keep this struct for the moment, maybe I will need more fields
#[derive(Default, Clone)]
struct Variable {
    eqs: HashSet<EqId>,
}

impl Variable {
    fn deg(&self) -> usize {
        self.eqs.len()
    }
}

struct Equation {
    coefs: HashMap<VarId, i32>, // var id -> coef
    rhs: Point<f32>,            // check later if I have to use floating point arithmetic here
}

impl Equation {
    fn parse<'a>(desc: &'a str, name_map: &mut HashMap<&'a str, VarId>) -> Self {
        let tokens: Vec<_> = desc.split(&[' ', ',']).collect();
        let (vc, rhs) = if tokens.len() == 5 {
            // A is at x,y
            (
                vec![(tokens[0], 1)],
                Point(tokens[3].parse().unwrap(), tokens[4].parse().unwrap()),
            )
        } else if tokens[4] == "from" {
            // A is x,y from B
            (
                vec![(tokens[0], 1), (tokens[5], -1)],
                Point(tokens[2].parse().unwrap(), tokens[3].parse().unwrap()),
            )
        } else {
            // A is between B and C
            (
                vec![(tokens[0], 2), (tokens[3], -1), (tokens[5], -1)],
                Point(0f32, 0f32),
            )
        };
        let mut coefs = HashMap::with_capacity(vc.len());
        for (name, coef) in vc {
            let next = name_map.len();
            let id = *name_map.entry(name).or_insert(next);
            *coefs.entry(id).or_insert(0) += coef;
        }
        Equation { coefs, rhs }
    }

    fn deg(&self) -> usize {
        self.coefs.len()
    }

    fn substitute(&mut self, var_id: VarId, value: Point<f32>) {
        let coef = self.coefs.remove(&var_id).unwrap_or(0);
        self.rhs -= value * (coef as f32);
    }
}

struct Solver {
    all_vars: Vec<Variable>, // owns all variables, the other containers hold indices of this one
    all_eqs: Vec<Equation>,  // owns all equatins, the other containers hold indices of this one

    deg1_vars: HashSet<VarId>,
    deg1_eqs: HashSet<EqId>,

    peeled_eqs: Vec<EqId>,
    fixed_vars: Vec<Option<Point<f32>>>,

    shovel_id: VarId,
    x_id: VarId,
}

impl Solver {
    fn parse(input: &str) -> Self {
        // Phase 1: create equations
        let mut name_map = HashMap::new();
        let all_eqs: Vec<_> = input
            .lines()
            .map(|l| Equation::parse(l, &mut name_map))
            .collect();
        // Phase 2: create the variables and link them to the equations
        let mut all_vars = vec![Variable::default(); name_map.len()];
        for (eq_id, eq) in all_eqs.iter().enumerate() {
            for &var_id in eq.coefs.keys() {
                all_vars[var_id].eqs.insert(eq_id);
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
        let peeled_eqs = Vec::with_capacity(all_vars.len());
        let fixed_vars = vec![None; all_vars.len()];
        let &shovel_id = name_map.get("SHOVEL").unwrap();
        let &x_id = name_map.get("X").unwrap();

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
        while !self.deg1_eqs.is_empty() || !self.deg1_vars.is_empty() {
            if !self.deg1_eqs.is_empty() {
                self.peel_eq(*self.deg1_eqs.iter().next().unwrap());
            } else {
                self.peel_var(*self.deg1_vars.iter().next().unwrap());
            }
        }
    }

    /// Peel equation of the form eq: c * X = rhs
    /// X = rhs / c becomes fixed
    /// Substitute X in all equations it participates
    fn peel_eq(&mut self, eq_id: EqId) {
        let eq = &self.all_eqs[eq_id];
        debug_assert_eq!(eq.deg(), 1, "Equation degree != 1");
        //self.deg1_eqs.remove(&eq_id);
        let (&x_id, &c) = eq.coefs.iter().next().expect("deg-1 eq has no var");
        let value = eq.rhs / (c as f32);
        self.fixed_vars[x_id] = Some(value);
        self.deg1_vars.remove(&x_id); // if x was of degree 1

        // substitute the varible in all equations it participates
        for &e_id in &self.all_vars[x_id].eqs {
            let e = &mut self.all_eqs[e_id];
            e.substitute(x_id, value);
            // the degre of e is one less now
            if e.deg() == 1 {
                self.deg1_eqs.insert(e_id);
            } else if e.deg() == 0 {
                // the equation must be 0 = 0
                debug_assert!(e.rhs == Point(0f32, 0f32), "The rhs is not 0");
                self.deg1_eqs.remove(&e_id);
            }
        }
    }

    /// A variable X that participates in a single equation E
    /// Its value can always be fixed so that E is satisfied
    /// We can detach the variables tha participate in E
    /// and save E in peeled_eqs, so that we can fix X
    /// when the other variables of E are fixed
    fn peel_var(&mut self, x_id: VarId) {
        let x = &self.all_vars[x_id];
        debug_assert_eq!(x.deg(), 1, "Variable of degree != 1");
        self.deg1_vars.remove(&x_id);
        let &e_id = x.eqs.iter().next().expect("deg-1 var has no eq");
        self.peeled_eqs.push(e_id);
        for &y_id in self.all_eqs[e_id].coefs.keys() {
            let y = &mut self.all_vars[y_id];
            y.eqs.remove(&e_id);
            if y.deg() == 1 {
                self.deg1_vars.insert(y_id);
            } else if y.deg() == 0 && y_id != x_id {
                self.deg1_vars.remove(&y_id);
                // This is the most subtle moment
                // X does not appear in any equation left,
                // but it can appear in already peeled equations.
                // Give it an arbitrary value, so that the peeled equations can be solved
                self.fixed_vars[y_id] = Some(Point(0f32, 0f32));
            }
        }
    }

    fn solve_peeled_eqs(&mut self) {
        for &eq_id in self.peeled_eqs.iter().rev() {
            let eq = &mut self.all_eqs[eq_id];
            let var_ids: Vec<_> = eq.coefs.keys().copied().collect();
            for x_id in var_ids {
                if let Some(value) = self.fixed_vars[x_id] {
                    eq.substitute(x_id, value);
                }
            }
            if eq.deg() == 1 {
                let (&x_id, &c) = eq.coefs.iter().next().expect("deg-1 eq has no var");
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
    s.solve_peeled_eqs();
    let pos = s.fixed_vars[s.shovel_id].unwrap();
    let part1 = format!("{},{}", pos.0.round() as i32, pos.1.round() as i32);
    let pos = s.fixed_vars[s.x_id].unwrap();
    let part2 = format!("{},{}", pos.0.round() as i32, pos.1.round() as i32);
    (part1, part2)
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
}
