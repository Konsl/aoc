use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

use itertools::Itertools;

advent_of_code::solution!(10);

#[derive(Debug, Clone)]
struct Region {
    pub width: usize,
    pub height: usize,

    pub map: Vec<bool>,
    pub start: Vec<(usize, usize)>,
    pub target: Vec<(usize, usize)>,
}

impl Region {
    pub fn new(width: usize, region: &str) -> Self {
        let region = region.as_bytes();
        let height = region.len() / width;
        let mut map = vec![false; region.len()];
        let mut start = Vec::new();
        let mut target = Vec::new();

        for x in 0..width {
            for y in 0..height {
                let i = y * width + x;

                match region[i] {
                    b'#' => map[i] = true,
                    b'.' => (),
                    b'@' => start.push((x, y)),
                    b'S' => target.push((x, y)),
                    _ => unreachable!(),
                }
            }
        }

        Self {
            width,
            height,
            map,
            start,
            target,
        }
    }

    fn try_move(&self, source: (usize, usize), offset: (i8, i8)) -> Option<(usize, usize)> {
        let nx = source
            .0
            .checked_add_signed(offset.0 as isize)
            .and_then(|nx| (nx < self.width).then_some(nx))?;
        let ny = source
            .1
            .checked_add_signed(offset.1 as isize)
            .and_then(|ny| (ny < self.height).then_some(ny))?;

        (!self.map[ny * self.width + nx]).then_some((nx, ny))
    }

    pub fn path_len(&self, source: (usize, usize), target: (usize, usize)) -> u64 {
        fn h(a: (usize, usize), b: (usize, usize)) -> u64 {
            a.0.abs_diff(b.0) as u64 + a.1.abs_diff(b.1) as u64
        }

        let mut score = HashMap::<(usize, usize), u64>::new();
        score.insert(source, 0);
        let mut queue = BinaryHeap::<Reverse<(u64, (usize, usize))>>::new();
        queue.push(Reverse((0, source)));

        while let Some(Reverse((_, current))) = queue.pop() {
            if current == target {
                return score[&current];
            }

            for offset in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let Some(next) = self.try_move(current, offset) else {
                    continue;
                };

                let nscore = score[&current] + 1;
                if nscore < score.get(&next).copied().unwrap_or(u64::MAX) {
                    score.insert(next, nscore);
                    queue.push(Reverse((nscore + h(target, next), next)));
                }
            }
        }

        // panic!("{:?} is not reachable from {:?}", target, source)
        u64::MAX
    }

    pub fn multi_path_len(&self, source: Vec<(usize, usize)>, target: Vec<(usize, usize)>) -> u64 {
        fn h(a: &[(usize, usize)], b: &[(usize, usize)]) -> u64 {
            a.iter()
                .zip(b.iter())
                .map(|(a, b)| a.0.abs_diff(b.0) as u64 + a.1.abs_diff(b.1) as u64)
                .max()
                .unwrap()
        }

        let mut score = HashMap::<Vec<(usize, usize)>, u64>::new();
        score.insert(source.clone(), 0);
        let mut queue = BinaryHeap::<Reverse<(u64, Vec<(usize, usize)>)>>::new();
        queue.push(Reverse((0, source.clone())));

        while let Some(Reverse((_, current))) = queue.pop() {
            if current == target {
                return score[&current];
            }

            for offset in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let mut any_moved = false;
                let next = current
                    .iter()
                    .map(|c| match self.try_move(*c, offset) {
                        Some(n) => {
                            any_moved = true;
                            n
                        }
                        None => *c,
                    })
                    .collect_vec();
                if !any_moved {
                    continue;
                }

                let nscore = score[&current] + 1;
                if nscore < score.get(&next).copied().unwrap_or(u64::MAX) {
                    score.insert(next.clone(), nscore);
                    queue.push(Reverse((nscore + h(&target, &next), next)));
                }
            }
        }

        // panic!("{:?} is not reachable from {:?}", target, source)
        u64::MAX
    }

    pub fn valid_pairs(&self) -> ValidPairs<'_> {
        ValidPairs::new(self)
    }
}

struct ValidPairs<'a> {
    region: &'a Region,
    reachable: Vec<Vec<(usize, usize)>>,
    options: Vec<Vec<(usize, usize)>>,
    indices: Vec<usize>,
}

impl<'a> ValidPairs<'a> {
    pub fn new(region: &'a Region) -> Self {
        let reachable = region
            .start
            .iter()
            .map(|s| {
                region
                    .target
                    .iter()
                    .copied()
                    .filter(|t| region.path_len(*s, *t) < u64::MAX)
                    .collect()
            })
            .collect();

        let mut iter = Self {
            region,
            reachable,
            options: vec![vec![]; region.start.len()],
            indices: vec![0; region.start.len()],
        };

        if !iter.generate_options(0) {
            iter.increment();
        }

        iter
    }

    fn increment(&mut self) -> bool {
        loop {
            let Some(index) = self.try_increment() else {
                return false;
            };
            if self.generate_options(index + 1) {
                return true;
            }
        }
    }

    fn try_increment(&mut self) -> Option<usize> {
        let (index, _) = self
            .indices
            .iter()
            .copied()
            .enumerate()
            .rev()
            .find(|(i, n)| *n + 1 < self.options[*i].len())?;

        self.indices[index] += 1;
        self.indices[index..].fill(0);

        Some(index)
    }

    fn generate_options(&mut self, start: usize) -> bool {
        let mut used: HashSet<_> = self
            .indices
            .iter()
            .take(start)
            .enumerate()
            .map(|(i, n)| self.options[i][*n])
            .collect();

        for (i, n) in self.indices.iter().enumerate().skip(start) {
            assert_eq!(*n, 0);

            let options = self.reachable[i]
                .iter()
                .copied()
                .filter(|t| !used.contains(t))
                .collect_vec();

            if options.is_empty() {
                return false;
            }

            used.insert(options[0]);

            self.options[i] = options;
        }

        true
    }
}

impl<'a> Iterator for ValidPairs<'a> {
    type Item = Vec<((usize, usize), (usize, usize))>;

    fn next(&mut self) -> Option<Self::Item> {
        let values: Option<Self::Item> = self
            .indices
            .iter()
            .enumerate()
            .map(|(i, n)| {
                self.options[i]
                    .get(*n)
                    .copied()
                    .map(|t| (self.region.start[i], t))
            })
            .collect();

        if values.is_some() && !self.increment() {
            self.options[0] = vec![];
        }
        values
    }
}

fn parse_input(input: &str) -> Vec<Region> {
    let mut current = None;
    let mut regions = Vec::new();

    for line in input.trim().lines().map(str::trim) {
        let Some((width, ref mut region)) = current else {
            if line.is_empty() {
                continue;
            }
            current = Some((line.len(), line.to_owned()));
            continue;
        };

        if line.is_empty() {
            regions.push(Region::new(width, region));
            current = None;
            continue;
        }

        assert_eq!(width, line.len());
        *region += line;
    }

    if let Some((width, region)) = current.take() {
        regions.push(Region::new(width, &region));
    }

    regions
}

pub fn part_one(input: &str) -> Option<u64> {
    let regions = parse_input(input);

    /* let string = regions[0]
        .map
        .chunks(regions[0].width)
        .map(|b| {
            b.iter()
                .map(|b| if *b { '#' } else { ' ' })
                .collect::<String>()
        })
        .join("\n");
    println!("{}", string); */

    Some(
        regions
            .iter()
            .map(|region| {
                region
                    .valid_pairs()
                    .map(|pairs| {
                        pairs
                            .into_iter()
                            .map(|(s, t)| region.path_len(s, t))
                            .fold(0u64, |a, b| a.saturating_add(b))
                    })
                    .min()
                    .unwrap()
            })
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let regions = parse_input(input);

    Some(
        regions
            .iter()
            .map(|region| {
                region
                    .valid_pairs()
                    .map(|pairs| {
                        let starts = pairs.iter().map(|(s, _)| *s).collect_vec();
                        let targets = pairs.iter().map(|(_, t)| *t).collect_vec();

                        region.multi_path_len(starts, targets)
                    })
                    .min()
                    .unwrap()
            })
            .product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
