use std::collections::HashSet;

use itertools::Itertools;

advent_of_code::solution!(5);

enum Operation {
    None,
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Operation {
    pub fn apply(&self, n: u64) -> u64 {
        match self {
            Self::None => n,
            Self::Append(btn) => (n.to_string() + &btn.to_string()).parse().unwrap(),
            Self::Multiply(btn) => n * btn,
            Self::Divide(btn) => n / btn,
            Self::Replace(a, b) => n
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{n:o}").parse().unwrap(),
            Self::Backspace => n / 10,
        }
    }

    pub fn parse(btn: &str) -> Option<Self> {
        let btn = btn.strip_circumfix('[', ']')?;
        match btn {
            "oct" => return Some(Self::Octal),
            "bksp" => return Some(Self::Backspace),
            _ => (),
        }

        if let Some(divisor) = btn.strip_prefix('/') {
            return divisor.parse().ok().map(Self::Divide);
        } else if let Some(factor) = btn.strip_prefix('*') {
            return factor.parse().ok().map(Self::Multiply);
        }

        let halves = btn.splitn(2, "->").collect_vec();
        if halves.len() == 2 {
            let a = halves[0].parse().ok()?;
            let b = halves[1].parse().ok()?;
            Some(Self::Replace(a, b))
        } else {
            btn.parse().ok().map(Self::Append)
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut buttons = input
        .split_whitespace()
        .map(Operation::parse)
        .map(Option::unwrap)
        .collect_vec();
    buttons.push(Operation::None);

    let mut nums = HashSet::new();
    for selected in [buttons.iter(), buttons.iter(), buttons.iter()]
        .into_iter()
        .multi_cartesian_product()
    {
        let mut num = 0u64;
        for btn in selected.into_iter() {
            num = btn.apply(num);
        }

        nums.insert(num);
    }

    Some(nums.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = input
        .split_whitespace()
        .map(Operation::parse)
        .map(Option::unwrap)
        .collect_vec();

    let mut queue = vec![0u64];
    let mut results = HashSet::new();
    while let Some(value) = queue.pop() {
        results.insert(value);

        for btn in buttons.iter() {
            let new_value = btn.apply(value);
            if new_value > 9999 {
                continue;
            }

            if !results.contains(&new_value) {
                queue.push(new_value);
            }
        }
    }

    Some(results.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
