use std::collections::HashMap;

use itertools::Itertools;
use regex::Regex;
use z3::{Solver, ast::Real};

advent_of_code::solution!(7);

#[derive(Debug)]
enum Location {
    Absolute(String, i64, i64),
    Relative(String, String, i64, i64),
    Midpoint(String, String, String),
}

impl Location {
    pub fn get_variables(&self) -> Vec<&str> {
        match self {
            Self::Absolute(name, _, _) => vec![name],
            Self::Relative(name, origin, _, _) => vec![name, origin],
            Self::Midpoint(name, a, b) => vec![name, a, b],
        }
    }

    pub fn num_unknowns(&self, known: &HashMap<String, (i64, i64)>) -> usize {
        self.get_variables()
            .into_iter()
            .filter(|var| !known.contains_key(*var))
            .count()
    }

    pub fn try_collapse(&self, known: &mut HashMap<String, (i64, i64)>) -> bool {
        let num_unknowns = self.num_unknowns(known);
        if num_unknowns == 0 {
            return true;
        }
        if num_unknowns > 1 {
            return false;
        }

        match self {
            Self::Absolute(name, x, y) => {
                known.insert(name.clone(), (*x, *y));
            }
            Self::Relative(name, origin, dx, dy) => {
                if let Some(origin) = known.get(origin) {
                    let coords = (origin.0 + dx, origin.1 + dy);
                    known.insert(name.clone(), coords);
                } else {
                    let coords = known.get(name).unwrap();
                    let coords = (coords.0 - dx, coords.1 - dy);
                    known.insert(origin.clone(), coords);
                }
            }
            Self::Midpoint(name, a, b) => {
                let v_mid = known.get(name);
                let v_a = known.get(a);
                let v_b = known.get(b);

                #[allow(clippy::unnecessary_unwrap)]
                if v_mid.is_none() {
                    let (v_a, v_b) = (v_a.unwrap(), v_b.unwrap());
                    assert_eq!((v_a.0 + v_b.0).rem_euclid(2), 0);
                    assert_eq!((v_a.1 + v_b.1).rem_euclid(2), 0);
                    let coords = ((v_a.0 + v_b.0) / 2, (v_a.1 + v_b.1) / 2);
                    known.insert(name.clone(), coords);
                } else if v_a.is_none() {
                    let (v_mid, v_b) = (v_mid.unwrap(), v_b.unwrap());
                    let coords = (v_mid.0 * 2 - v_b.0, v_mid.1 * 2 - v_b.1);
                    known.insert(a.clone(), coords);
                } else {
                    let (v_mid, v_a) = (v_mid.unwrap(), v_a.unwrap());
                    let coords = (v_mid.0 * 2 - v_a.0, v_mid.1 * 2 - v_a.1);
                    known.insert(b.clone(), coords);
                }
            }
        }

        true
    }

    pub fn parse(spec: &str) -> Self {
        let pattern_absolute = Regex::new(r"^(\S+) is at ([0-9,+-]+)$").unwrap();
        let pattern_relative = Regex::new(r"^(\S+) is ([0-9,+-]+) from (\S+)$").unwrap();
        let pattern_midpoint = Regex::new(r"^(\S+) is between (\S+) and (\S+)$").unwrap();

        if let Some(captures) = pattern_absolute.captures(spec) {
            let [x, y]: [i64; 2] = captures[2]
                .split(',')
                .map(str::parse)
                .map(Result::unwrap)
                .collect_array()
                .unwrap();

            return Self::Absolute(captures[1].to_owned(), x, y);
        }

        if let Some(captures) = pattern_relative.captures(spec) {
            let [dx, dy]: [i64; 2] = captures[2]
                .split(',')
                .map(str::parse)
                .map(Result::unwrap)
                .collect_array()
                .unwrap();

            return Self::Relative(captures[1].to_owned(), captures[3].to_owned(), dx, dy);
        }

        if let Some(captures) = pattern_midpoint.captures(spec) {
            return Self::Midpoint(
                captures[1].to_owned(),
                captures[2].to_owned(),
                captures[3].to_owned(),
            );
        }

        unreachable!()
    }

    pub fn test_midpoint_equivalence<'a>(a: &'a Location, b: &'a Location) -> Option<[&'a str; 2]> {
        let Self::Midpoint(a1, a2, a3) = a else {
            return None;
        };
        let Self::Midpoint(b1, b2, b3) = b else {
            return None;
        };

        if (a2 == b2 && a3 == b3) || (a2 == b3 && a3 == b2) {
            return Some([a1, b1]);
        }

        if a1 == b1 && a2 == b2 {
            return Some([a3, b3]);
        }
        if a1 == b1 && a3 == b3 {
            return Some([a2, b2]);
        }
        if a1 == b1 && a2 == b3 {
            return Some([a3, b2]);
        }
        if a1 == b1 && a3 == b2 {
            return Some([a2, b3]);
        }

        None
    }
}

fn parse_input(input: &str) -> Vec<Location> {
    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(Location::parse)
        .collect()
}

fn find_simple(input: &str, target: &str) -> (i64, i64) {
    let mut specs = parse_input(input);

    let mut solution = HashMap::<String, (i64, i64)>::new();
    let mut midpoint_test = false;
    while !solution.contains_key(target) {
        if midpoint_test {
            let mut midpoint_merges = 0;

            for [a, b] in specs.iter().array_combinations() {
                let Some([n1, n2]) = Location::test_midpoint_equivalence(a, b) else {
                    continue;
                };

                if let Some(n1) = solution.get(n1)
                    && !solution.contains_key(n2)
                {
                    solution.insert(n2.to_owned(), *n1);
                    midpoint_merges += 1;
                } else if let Some(n2) = solution.get(n2)
                    && !solution.contains_key(n1)
                {
                    solution.insert(n1.to_owned(), *n2);
                    midpoint_merges += 1;
                }
            }

            // println!("merging {} midpoint rules", midpoint_merges);

            if midpoint_merges > 0 {
                continue;
            }
        }

        let solveable = specs
            .iter()
            .filter(|l| l.num_unknowns(&solution) == 1)
            .collect_vec();
        // println!("collapsing: {} rules", solveable.len());

        if solveable.is_empty() {
            if !midpoint_test {
                midpoint_test = true;
                continue;
            }

            println!("{}", solution.keys().join(", "));
            specs.into_iter().for_each(|l| eprintln!("{:?}", l));

            unreachable!()
        }

        for l in solveable {
            assert!(l.try_collapse(&mut solution));
        }
        specs.retain(|l| l.num_unknowns(&solution) > 0);
    }

    solution.remove(target).unwrap()
}

struct Variables(elsa::FrozenMap<String, Box<Real>>);
impl Variables {
    pub fn new() -> Self {
        Self(elsa::FrozenMap::new())
    }

    pub fn get(&self, name: &str, axis: &str) -> &Real {
        let name = format!("{name}.{axis}");

        if let Some(var) = self.0.get(&name) {
            var
        } else {
            let var = Real::fresh_const(&name);
            self.0.insert(name, var.into())
        }
    }
}

fn find_z3(input: &str, target: &str) -> (i64, i64) {
    let rules = parse_input(input);

    let vars = Variables::new();
    let solver = Solver::new();

    for rule in rules {
        match rule {
            Location::Absolute(name, x, y) => {
                solver.assert(vars.get(&name, "x").eq(Real::from_rational(x, 1)));
                solver.assert(vars.get(&name, "y").eq(Real::from_rational(y, 1)));
            }
            Location::Relative(name, other, dx, dy) => {
                solver.assert(
                    vars.get(&name, "x")
                        .eq(vars.get(&other, "x") + Real::from_rational(dx, 1)),
                );
                solver.assert(
                    vars.get(&name, "y")
                        .eq(vars.get(&other, "y") + Real::from_rational(dy, 1)),
                );
            }
            Location::Midpoint(name, a, b) => {
                solver.assert(
                    (vars.get(&name, "x") * Real::from_rational(2, 1))
                        .eq(vars.get(&a, "x") + vars.get(&b, "x")),
                );
                solver.assert(
                    (vars.get(&name, "y") * Real::from_rational(2, 1))
                        .eq(vars.get(&a, "y") + vars.get(&b, "y")),
                );
            }
        }
    }

    let solutions: Vec<[(i64, i64); 2]> = solver
        .solutions([vars.get(target, "x"), vars.get(target, "y")], false)
        .take(10)
        .map(|s| {
            s.iter()
                .map(Real::as_rational)
                .map(Option::unwrap)
                .collect_array()
                .unwrap()
        })
        .collect();

    /* for [(x1, x2), (y1, y2)] in solutions.iter() {
        println!("found solution: {}/{},{}/{}", x1, x2, y1, y2);
    } */
    assert_eq!(solutions.len(), 1, "not exactly one solution");

    let [(x, dx), (y, dy)] = solutions[0];
    assert_eq!((dx, dy), (1, 1));
    (x, y)
}

pub fn part_one(input: &str) -> Option<String> {
    let (x, y) = find_simple(input, "SHOVEL");
    Some(format!("{},{}", x, y))
}

pub fn part_two(input: &str) -> Option<String> {
    let (x, y) = find_z3(input, "X");
    Some(format!("{},{}", x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_owned()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
