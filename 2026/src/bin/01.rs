use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = HashMap::<u64, u64>::new();
    for l in input.lines() {
        let a = l.parse::<u64>().unwrap();
        *counts.entry(a).or_default() += 1;
    }

    let mut v = counts.into_iter().collect::<Vec<_>>();
    v.sort_by_key(|e| e.1);
    v.reverse();

    Some(v.into_iter().take(3).map(|e| e.0).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = HashMap::<u64, u64>::new();
    for l in input.lines() {
        let a = l.parse::<u64>().unwrap();
        *counts.entry(a).or_default() += 1;
    }

    let mut v = counts.into_iter().collect::<Vec<_>>();
    v.sort_by_key(|e| e.1);

    Some(v.into_iter().take(3).map(|e| e.0).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
