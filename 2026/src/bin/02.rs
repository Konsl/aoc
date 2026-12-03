use std::collections::HashMap;

advent_of_code::solution!(2);

fn get_color_id(color: char) -> i64 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn get_diff(pos: i64, color: i64) -> i64 {
    let diff = (color - pos).rem_euclid(6);
    if diff == 0 { 6 } else { diff }
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = input.trim();

    let mut pos = get_color_id(input.chars().next().unwrap());
    for color in input.chars().skip(1) {
        let color = get_color_id(color);
        let diff = get_diff(pos, color);

        pos += diff;
    }

    Some(pos as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.trim();
    let mut colors = HashMap::<i64, i64>::new();

    for c in input.chars() {
        let color = get_color_id(c);
        *colors.entry(color).or_default() += 1;
    }

    let mut pos = 0;
    while let Some(&best) = colors.keys().max_by_key(|c| get_diff(pos, **c)) {
        pos += get_diff(pos, best);

        let count = colors.remove(&best).unwrap();
        pos += 6 * (count - 1);
    }

    Some(pos as u64)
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
