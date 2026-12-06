use std::collections::{HashMap, HashSet};

use itertools::Itertools;

advent_of_code::solution!(6);

fn parse_graph(input: &str) -> HashSet<(u64, u64)> {
    let mut connections = HashSet::new();
    for l in input.lines() {
        let l = l.trim();
        if l.is_empty() {
            continue;
        }

        let [start, other] = l.split('-').collect_array().unwrap();
        let start: u64 = start.parse().unwrap();
        let other: Vec<u64> = other
            .split(',')
            .map(str::parse)
            .map(Result::unwrap)
            .collect();

        for other in other {
            if start == other {
                continue;
            }

            let c = if start > other {
                (other, start)
            } else {
                (start, other)
            };
            connections.insert(c);
        }
    }

    connections
}

fn get_connected(edges: &HashSet<(u64, u64)>, node: u64) -> Vec<u64> {
    edges
        .iter()
        .filter_map(|(a, b)| {
            if *a == node {
                Some(*b)
            } else if *b == node {
                Some(*a)
            } else {
                None
            }
        })
        .collect()
}

fn shortest_path(edges: &HashSet<(u64, u64)>, start: u64, end: u64) -> u64 {
    let mut seen = HashSet::<u64>::new();
    let mut queue = HashSet::<u64>::new();
    queue.insert(start);

    let mut count = 0;
    loop {
        let mut new_queue = HashSet::<u64>::new();
        for node in queue.iter() {
            seen.insert(*node);
            if *node == end {
                return count;
            }

            let edges = get_connected(edges, *node);
            for e in edges {
                if queue.contains(&e) || seen.contains(&e) {
                    continue;
                }
                new_queue.insert(e);
            }
        }

        queue = new_queue;
        count += 1;
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut connections = parse_graph(input);
    let mut nodes: HashSet<_> = connections
        .iter()
        .copied()
        .flat_map(|(a, b)| [a, b])
        .collect();

    while nodes.len() > 1 {
        let mut edge_counts = HashMap::<u64, u64>::new();
        for (a, b) in connections.iter() {
            *edge_counts.entry(*a).or_default() += 1;
            *edge_counts.entry(*b).or_default() += 1;
        }

        for (node, _) in edge_counts.into_iter().filter(|(_, c)| *c <= 3) {
            nodes.remove(&node);
            connections.retain(|(a, b)| *a != node && *b != node);
        }
    }

    nodes.into_iter().next()
}

pub fn part_two(input: &str) -> Option<String> {
    let edges = parse_graph(input);
    let connected_3 = get_connected(&edges, 3);
    let left_3 = connected_3
        .iter()
        .copied()
        .find(|n| {
            shortest_path(&edges, *n, 1) < shortest_path(&edges, 3, 1)
                && shortest_path(&edges, *n, 2) < shortest_path(&edges, 3, 2)
        })
        .unwrap();
    let right_3 = connected_3
        .iter()
        .copied()
        .find(|n| {
            shortest_path(&edges, *n, 1) > shortest_path(&edges, 3, 1)
                && shortest_path(&edges, *n, 2) > shortest_path(&edges, 3, 2)
        })
        .unwrap();
    let top_3 = connected_3
        .iter()
        .copied()
        .find(|n| *n != left_3 && shortest_path(&edges, *n, 1) < shortest_path(&edges, 3, 1))
        .unwrap();
    let bottom_3 = connected_3
        .iter()
        .copied()
        .find(|n| *n != left_3 && shortest_path(&edges, *n, 2) < shortest_path(&edges, 3, 2))
        .unwrap();

    assert!(
        left_3 != right_3 && right_3 != top_3 && top_3 != bottom_3,
        "could not determine neighbors of 3"
    );

    let mut row_3 = HashMap::<u64, (i64, i64)>::new();
    row_3.insert(3, (56, 35));
    let mut queue = Vec::<u64>::new();
    queue.push(3);
    while let Some(node) = queue.pop() {
        let neighbors = get_connected(&edges, node);
        let node_pos = row_3[&node];
        for n in neighbors {
            if row_3.contains_key(&n) {
                continue;
            }

            let dc = shortest_path(&edges, n, 3);
            let dt = shortest_path(&edges, n, top_3);
            let db = shortest_path(&edges, n, bottom_3);

            // above or below queue node
            if dt < dc || db < dc {
                continue;
            }

            let dl = shortest_path(&edges, n, left_3);
            let x_diff = if dl < dc { -1 } else { 1 };

            row_3.insert(n, (node_pos.0 + x_diff, node_pos.1));
            queue.push(n);
        }
    }

    let mut column_3 = HashMap::<u64, (i64, i64)>::new();
    column_3.insert(3, (56, 35));
    let mut queue = Vec::<u64>::new();
    queue.push(3);
    while let Some(node) = queue.pop() {
        let neighbors = get_connected(&edges, node);
        let node_pos = column_3[&node];
        for n in neighbors {
            if column_3.contains_key(&n) {
                continue;
            }

            let dc = shortest_path(&edges, n, 3);
            let dl = shortest_path(&edges, n, left_3);
            let dr = shortest_path(&edges, n, right_3);

            // next to queue node
            if dl < dc || dr < dc {
                continue;
            }

            let dt = shortest_path(&edges, n, top_3);
            let y_diff = if dt < dc { -1 } else { 1 };

            column_3.insert(n, (node_pos.0, node_pos.1 + y_diff));
            queue.push(n);
        }
    }

    let coords_of = |node| {
        let (_, (x, _)) = row_3
            .iter()
            .min_by_key(|(n, _)| shortest_path(&edges, node, **n))
            .unwrap();
        let (_, (_, y)) = column_3
            .iter()
            .min_by_key(|(n, _)| shortest_path(&edges, node, **n))
            .unwrap();

        (*x, *y)
    };

    assert_eq!(
        coords_of(1),
        (47, 30),
        "calculated coords didn't match for node 1"
    );
    assert_eq!(
        coords_of(2),
        (29, 59),
        "calculated coords didn't match for node 2"
    );
    assert_eq!(
        coords_of(3),
        (56, 35),
        "calculated coords didn't match for node 3"
    );

    let (x, y) = coords_of(2026);
    Some(format!("{},{}", x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
