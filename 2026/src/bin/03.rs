advent_of_code::solution!(3);

fn parse_input(input: &str) -> (usize, Vec<bool>) {
    let n = input.lines().next().unwrap().trim().len();
    let mut buf = vec![false; n * n];

    for (y, l) in input.lines().enumerate() {
        let l = l.trim();
        if l.is_empty() {
            continue;
        }

        for (x, c) in l.chars().enumerate() {
            let val = match c {
                '#' => true,
                '.' => false,
                _ => unimplemented!(),
            };

            buf[y * n + x] = val;
        }
    }

    (n, buf)
}

pub fn part_one(input: &str) -> Option<u64> {
    let (n, buf) = parse_input(input);

    let mut c = 0;
    for s in 1..n {
        for x in 0..(n - s) {
            for y in 0..(n - s) {
                if buf[y * n + x]
                    && buf[y * n + (x + s)]
                    && buf[(y + s) * n + x]
                    && buf[(y + s) * n + (x + s)]
                {
                    c += 1;
                }
            }
        }
    }

    Some(c)
}

pub fn part_two(input: &str) -> Option<u64> {
    let (n, buf) = parse_input(input);

    let mut c = 0;
    for s in 1..n {
        for s2 in 0..s {
            for x in 0..(n - s) {
                for y in 0..(n - s) {
                    if buf[y * n + x + s2]
                        && buf[(y + s2) * n + (x + s)]
                        && buf[(y + s - s2) * n + x]
                        && buf[(y + s) * n + (x + s - s2)]
                    {
                        c += 1;
                    }
                }
            }
        }
    }

    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(5));
    }
}
