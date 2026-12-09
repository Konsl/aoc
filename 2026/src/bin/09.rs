use itertools::Itertools;

advent_of_code::solution!(9);

fn get_base_time(element: u8) -> u64 {
    match element {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn get_print_time(width: usize, height: usize, data: &[u8]) -> u64 {
    (0..width)
        .cartesian_product(0..height)
        .map(|(x, y)| (1 + x as u64 * 1000 + y as u64) * get_base_time(data[width * y + x]))
        .sum()
}

fn encode(data: &mut [u8]) {
    data.iter_mut().for_each(|e| {
        *e = match e {
            b'#' => 1 << 0,
            b'|' => 1 << 1,
            b'-' => 1 << 2,
            b'F' => 1 << 3,
            b'7' => 1 << 4,
            b'L' => 1 << 5,
            b'J' => 1 << 6,
            b'.' => 0b1111110,
            _ => unreachable!(),
        }
    });
}

fn decode(data: &mut [u8]) {
    data.iter_mut().for_each(|e| {
        *e = match e {
            0b000_0001 => b'#',
            0b000_0010 => b'|',
            0b000_0100 => b'-',
            0b000_1000 => b'F',
            0b001_0000 => b'7',
            0b010_0000 => b'L',
            0b100_0000 => b'J',
            _ => b'.',
        }
    });
}

fn left_edge(element: u8) -> bool {
    matches!(element, 2 | 4 | 6)
}

fn right_edge(element: u8) -> bool {
    matches!(element, 2 | 3 | 5)
}

fn top_edge(element: u8) -> bool {
    matches!(element, 1 | 5 | 6)
}

fn bottom_edge(element: u8) -> bool {
    matches!(element, 1 | 3 | 4)
}

fn check_lr(left: u8, right: u8) -> bool {
    right_edge(left) == left_edge(right)
}

fn check_tb(top: u8, bottom: u8) -> bool {
    bottom_edge(top) == top_edge(bottom)
}

fn iter_ones(value: u8) -> impl Iterator<Item = u8> + Clone {
    (value.lowest_one().unwrap()..=value.highest_one().unwrap())
        .filter_map(move |i| ((value & (1 << i)) != 0).then_some(i as u8))
}

fn test_loop(
    width: usize,
    height: usize,
    data: &mut [u8],
    sx: usize,
    sy: usize,
    num_blocked: usize,
    failed: &mut bool,
) {
    let mut dir = match data[width * sy + sx] {
        0b000_0010 => 1,
        0b000_0100 => 0,
        0b000_1000 => 0,
        0b001_0000 => 2,
        0b010_0000 => 0,
        0b100_0000 => 1,
        _ => {
            return;
        }
    };
    let (mut x, mut y) = (sx, sy);
    let mut n = 0;

    loop {
        (x, y) = match dir {
            0 => (x + 1, y),
            1 => (x, y - 1),
            2 => (x - 1, y),
            3 => (x, y + 1),
            _ => unreachable!(),
        };
        n += 1;

        let tile = data[width * y + x];
        dir = match (dir, tile) {
            (0, 0b000_0100) | (1, 0b000_1000) | (3, 0b010_0000) => 0,
            (1, 0b000_0010) | (2, 0b010_0000) | (0, 0b100_0000) => 1,
            (2, 0b000_0100) | (1, 0b001_0000) | (3, 0b100_0000) => 2,
            (3, 0b000_0010) | (2, 0b000_1000) | (0, 0b001_0000) => 3,
            _ => {
                return;
            }
        };

        if (x, y) == (sx, sy) {
            break;
        }
    }

    /* println!("found loop of length {} at {},{}", n, sx, sy);
    let mut d = data.to_owned();
    decode(&mut d);

    println!(
        "{}",
        d.chunks(width)
            .map(|c| String::from_utf8(c.to_vec()).unwrap())
            .join("\n")
    ); */

    if n != width * height - num_blocked {
        *failed = true;
    }
}

fn solve_pair(
    width: usize,
    height: usize,
    data: &mut [u8],
    index_a: usize,
    index_b: usize,
    check_fn: fn(u8, u8) -> bool,
    _label: &str,
    num_blocked: usize,
    changed: &mut bool,
    failed: &mut bool,
) {
    if *failed {
        return;
    }

    let (oa, ob) = (data[index_a], data[index_b]);

    let (mut a, mut b) = (0u8, 0u8);

    // println!("{}, a: {:#b}, {:?}", label, oa, iter_ones(oa).collect_vec());
    // println!("{}, b: {:#b}, {:?}", label, ob, iter_ones(ob).collect_vec());

    for (ca, cb) in iter_ones(oa)
        .cartesian_product(iter_ones(ob))
        .filter(|(a, b)| check_fn(*a, *b))
    {
        a |= 1 << ca;
        b |= 1 << cb;
    }

    // println!("result: {:#b}, {:#b}", a, b);

    *failed |= a == 0 || b == 0;

    if data[index_a] != a {
        data[index_a] = a;
        *changed = true;

        let (x, y) = (index_a % width, index_a / width);
        test_loop(width, height, data, x, y, num_blocked, failed);
    }

    if data[index_b] != b {
        data[index_b] = b;
        *changed = true;

        let (x, y) = (index_b % width, index_b / width);
        test_loop(width, height, data, x, y, num_blocked, failed);
    }
}

fn solve_edge<I: Iterator<Item = usize>>(
    width: usize,
    height: usize,
    data: &mut [u8],
    indices: I,
    check_fn: fn(u8) -> bool,
    num_blocked: usize,
    changed: &mut bool,
    failed: &mut bool,
) {
    if *failed {
        return;
    }

    for i in indices {
        let o = data[i];
        let mut new = 0u8;

        for c in iter_ones(o).filter(|v| check_fn(*v)) {
            new |= 1 << c;
        }

        *failed |= new == 0;

        if data[i] != new {
            data[i] = new;
            *changed = true;

            let (x, y) = (i % width, i / width);
            test_loop(width, height, data, x, y, num_blocked, failed);
        }
    }
}

fn solve(width: usize, height: usize, mut original: Vec<u8>, allow_collapse: bool) -> Vec<u8> {
    let num_blocked = original.iter().filter(|&el| *el == b'#').count();

    encode(&mut original);
    let mut stack: Vec<(usize, u8, Vec<u8>)> = Vec::new();

    let mut changed = true;
    let mut failed = false;
    while changed {
        changed = false;
        let data = stack
            .last_mut()
            .map(|(_, _, data)| data)
            .unwrap_or(&mut original);

        for x in 0..width {
            for y in 0..height {
                if x < width - 1 {
                    solve_pair(
                        width,
                        height,
                        data,
                        y * width + x,
                        y * width + x + 1,
                        check_lr,
                        "lr",
                        num_blocked,
                        &mut changed,
                        &mut failed,
                    );
                }
                if y < height - 1 {
                    solve_pair(
                        width,
                        height,
                        data,
                        y * width + x,
                        (y + 1) * width + x,
                        check_tb,
                        "tb",
                        num_blocked,
                        &mut changed,
                        &mut failed,
                    );
                }
            }
        }

        solve_edge(
            width,
            height,
            data,
            0..width,
            |e| !top_edge(e),
            num_blocked,
            &mut changed,
            &mut failed,
        );
        solve_edge(
            width,
            height,
            data,
            ((height - 1) * width)..(height * width),
            |e| !bottom_edge(e),
            num_blocked,
            &mut changed,
            &mut failed,
        );
        solve_edge(
            width,
            height,
            data,
            (0..(height * width)).step_by(width),
            |e| !left_edge(e),
            num_blocked,
            &mut changed,
            &mut failed,
        );
        solve_edge(
            width,
            height,
            data,
            ((width - 1)..(height * width)).step_by(width),
            |e| !right_edge(e),
            num_blocked,
            &mut changed,
            &mut failed,
        );

        if allow_collapse {
            if failed {
                loop {
                    let (i, el, _) = stack.pop().expect("board is not solveable");
                    let prev_board = stack
                        .last_mut()
                        .map(|(_, _, data)| data)
                        .unwrap_or(&mut original);

                    let used_options = (1 << (el + 1)) - 1;
                    let remaining_options = prev_board[i] & !used_options;

                    let Some(new_el) = remaining_options.lowest_one().map(|e| e as u8) else {
                        continue;
                    };
                    let mut new_board = prev_board.clone();
                    new_board[i] = 1 << new_el;
                    stack.push((i, new_el, new_board));

                    failed = false;
                    break;
                }
            } else if !changed {
                let mut new_board = data.clone();
                let i = new_board
                    .iter()
                    .enumerate()
                    .filter(|(_, el)| el.count_ones() > 1)
                    .min_by_key(|(_, el)| el.count_ones());
                let Some((i, _)) = i else {
                    continue;
                };

                let el_index = new_board[i].lowest_one().unwrap() as u8;
                new_board[i] = 1 << el_index;
                stack.push((i, el_index, new_board));

                changed = true;
            }
        }

        /* println!(
            "iteration: stack: {}, changed: {}, failed: {}",
            1 + stack.len(),
            changed,
            failed
        ); */
    }

    let mut result = stack
        .into_iter()
        .last()
        .map(|(_, _, data)| data)
        .unwrap_or(original);
    decode(&mut result);
    result
}

pub fn part_one(input: &str) -> Option<u64> {
    let width = input.lines().next().unwrap().trim().len();
    let mut data = input.replace(|c: char| c.is_whitespace(), "").into_bytes();
    let height = data.len().checked_div(width).unwrap();

    data = solve(width, height, data, false);

    /* println!(
        "{}",
        data.chunks(width)
            .map(|c| String::from_utf8(c.to_vec()).unwrap())
            .join("\n")
    ); */

    let print_time = get_print_time(width, height, &data);
    Some(print_time)
}

pub fn part_two(input: &str) -> Option<u64> {
    let width = input.lines().next().unwrap().trim().len();
    let mut data = input.replace(|c: char| c.is_whitespace(), "").into_bytes();
    let height = data.len().checked_div(width).unwrap();

    data = solve(width, height, data, true);

    /* println!(
        "{}",
        data.chunks(width)
            .map(|c| String::from_utf8(c.to_vec()).unwrap())
            .join("\n")
    ); */

    let print_time = get_print_time(width, height, &data);
    Some(print_time)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(50104));
    }

    #[test]
    fn test_part_one_2() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(662985));
    }
}
