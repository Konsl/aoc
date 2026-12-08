use std::collections::HashMap;

use itertools::Itertools;
use z3::{Solver, ast::Real};

advent_of_code::solution!(7);

#[derive(Debug)]
enum Location {
    Absolute(String, i64, i64),
    Relative(String, String, i64, i64),
    Midpoint(String, String, String),
}

impl Location {
    pub fn get_name(&self) -> &str {
        match self {
            Location::Absolute(name, _, _)
            | Location::Relative(name, _, _, _)
            | Location::Midpoint(name, _, _) => name,
        }
    }

    pub fn solve(
        &self,
        known: &mut HashMap<String, (i64, i64)>,
        rules: &HashMap<String, Vec<Location>>,
    ) {
        if known.contains_key(self.get_name()) {
            return;
        }

        match self {
            Self::Absolute(name, x, y) => {
                known.insert(name.clone(), (*x, *y));
            }
            Self::Relative(name, origin, dx, dy) => {
                rules[origin].first().unwrap().solve(known, rules);

                let origin = known[origin];
                let coords = (origin.0 + dx, origin.1 + dy);
                known.insert(name.clone(), coords);
            }
            Self::Midpoint(name, a, b) => {
                rules[a].first().unwrap().solve(known, rules);
                rules[b].first().unwrap().solve(known, rules);

                let a = known[a];
                let b = known[b];
                assert_eq!((a.0 + b.0).rem_euclid(2), 0);
                assert_eq!((a.1 + b.1).rem_euclid(2), 0);

                let coords = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
                known.insert(name.clone(), coords);
            }
        }
    }

    pub fn parse(spec: &str) -> Self {
        fn parse_coord(coord: &str) -> (i64, i64) {
            let (x, y) = coord.split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        }

        if let Some((name, coord)) = spec.split_once(" is at ") {
            let (x, y) = parse_coord(coord);
            return Self::Absolute(name.to_owned(), x, y);
        }

        if let Some((first_half, origin)) = spec.split_once(" from ") {
            let (name, coord) = first_half.split_once(" is ").unwrap();
            let (x, y) = parse_coord(coord);

            return Self::Relative(name.to_owned(), origin.to_owned(), x, y);
        }

        if let Some((name, second_half)) = spec.split_once(" is between ") {
            let (a, b) = second_half.split_once(" and ").unwrap();
            return Self::Midpoint(name.to_owned(), a.to_owned(), b.to_owned());
        }

        unreachable!()
    }
}

fn parse_input(input: &str) -> HashMap<String, Vec<Location>> {
    let mut map = HashMap::<String, Vec<Location>>::new();

    for rule in input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(Location::parse)
    {
        map.entry(rule.get_name().to_owned())
            .or_default()
            .push(rule);
    }

    map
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

    for rule in rules.into_values().flatten() {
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
    let rules = parse_input(input);
    let mut solution = HashMap::new();
    rules["SHOVEL"]
        .first()
        .unwrap()
        .solve(&mut solution, &rules);

    let (x, y) = solution["SHOVEL"];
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
