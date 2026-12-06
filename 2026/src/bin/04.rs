advent_of_code::solution!(4);

fn solve_code(code: &[u8]) -> u64 {
    'segment: for n in 1..code.len() {
        for i in 0..n {
            let mut symbol = None;

            for c in code.iter().skip(i).step_by(n) {
                if *c == b'?' {
                    continue;
                }

                if let Some(symbol) = symbol {
                    if symbol != c {
                        continue 'segment;
                    }
                } else {
                    symbol = Some(c);
                }
            }
        }

        return n as u64;
    }

    code.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                (!line.is_empty()).then(|| solve_code(line.as_bytes()))
            })
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.replace(|c: char| c.is_whitespace(), "");
    Some(solve_code(input.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
