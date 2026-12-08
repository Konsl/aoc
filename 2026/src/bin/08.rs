use integer_sqrt::IntegerSquareRoot;

advent_of_code::solution!(8);

fn parse_input(input: &str) -> (Vec<u8>, usize, usize) {
    let mut lines = input.trim().lines();
    let seed = lines
        .next()
        .unwrap()
        .trim()
        .strip_prefix("Seed: ")
        .unwrap()
        .as_bytes()
        .to_vec();
    let start = lines
        .next()
        .unwrap()
        .trim()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1;
    let length = lines
        .next()
        .unwrap()
        .trim()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();

    (seed, start, length)
}

fn sample_seed(seed: &[u8], mut index: usize) -> u8 {
    while index >= seed.len() {
        let segment = ((8 * (index - seed.len()) + 1).integer_sqrt() - 1) / 2;

        let segment_start = (segment * (segment + 1)) / 2;
        let segment_length = segment + 1;

        let index_in_segment = index - seed.len() - segment_start;
        let segment_origin = segment;
        let segment_origin_offset = segment_length - 1 - index_in_segment;

        index = segment_origin + segment_origin_offset;
    }

    seed[index]
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);

    let mut output = vec![];
    for i in start..(start + length) {
        output.push(sample_seed(&seed, i));
    }
    Some(String::from_utf8(output).unwrap())
}

pub fn part_two(input: &str) -> Option<String> {
    let (seed, mut start, length) = parse_input(input);
    start += 100000000000000;

    let mut output = vec![];
    for i in start..(start + length) {
        output.push(sample_seed(&seed, i));
    }
    Some(String::from_utf8(output).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_owned()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_owned()));
    }
}
