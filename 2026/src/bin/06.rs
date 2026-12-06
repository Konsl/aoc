use std::collections::HashSet;

use itertools::Itertools;
use petgraph::{
    algo::dijkstra,
    graph::{NodeIndex, UnGraph},
};

advent_of_code::solution!(6);

fn parse_graph(input: &str) -> UnGraph<u32, ()> {
    let edges = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .flat_map(|l| {
            let (start, other) = l.split_once("-").unwrap();
            let start = start.parse::<u32>().unwrap();

            other
                .split(",")
                .map(str::parse)
                .map(Result::unwrap)
                .map(move |other| (start, other))
        });
    UnGraph::from_edges(edges)
}

fn follow_edge(
    graph: &UnGraph<u32, ()>,
    corner: NodeIndex,
    first_step: NodeIndex,
) -> Vec<NodeIndex> {
    let mut edge = vec![corner, first_step];
    let (mut edge_prev, mut edge_last) = (corner, first_step);

    while graph.neighbors(edge_last).count() > 2 {
        let next = graph
            .neighbors(edge_last)
            .find(|n| *n != edge_prev && graph.neighbors(*n).count() < 4)
            .unwrap();
        edge.push(next);
        (edge_prev, edge_last) = (edge_last, next);
    }

    edge
}

pub fn part_one(input: &str) -> Option<u64> {
    let graph = parse_graph(input);

    let corner = graph
        .node_indices()
        .find(|n| graph.neighbors(*n).count() == 2)
        .unwrap();
    let edge_start = graph.neighbors(corner).next().unwrap();
    let edge = follow_edge(&graph, corner, edge_start);

    let center_index = edge.len() / 2;
    let mut edge_center = edge[center_index];
    assert_eq!(
        graph.neighbors(edge_center).count(),
        3,
        "graph is too small"
    );

    let mut edge_left = edge[center_index - 1];
    let mut edge_right = edge[center_index + 1];
    let mut edge_prev_center = edge_center;
    edge_center = graph
        .neighbors(edge_center)
        .find(|n| *n != edge_left && *n != edge_right)
        .unwrap();

    let mut steps = 1;
    while steps < center_index {
        let left_neighbors: HashSet<_> = graph.neighbors(edge_left).collect();
        let right_neighbors: HashSet<_> = graph.neighbors(edge_right).collect();
        let mut center_neighbors: HashSet<_> = graph.neighbors(edge_center).collect();
        center_neighbors.remove(&edge_prev_center);

        let new_left = *center_neighbors
            .intersection(&left_neighbors)
            .next()
            .unwrap();
        let new_right = *center_neighbors
            .intersection(&right_neighbors)
            .next()
            .unwrap();

        center_neighbors.remove(&new_left);
        center_neighbors.remove(&new_right);
        let new_center = center_neighbors.into_iter().next().unwrap();

        (edge_left, edge_right) = (new_left, new_right);
        (edge_prev_center, edge_center) = (edge_center, new_center);
        steps += 1;
    }

    Some(edge_center.index() as u64)
}

pub fn part_two(input: &str) -> Option<String> {
    let graph = parse_graph(input);
    let corner = graph
        .node_indices()
        .find(|n| graph.neighbors(*n).count() == 2)
        .unwrap();
    let [edge1_start, edge2_start] = graph.neighbors(corner).collect_array().unwrap();
    let (edge1, edge2) = (
        follow_edge(&graph, corner, edge1_start),
        follow_edge(&graph, corner, edge2_start),
    );

    let get_indices = |node: NodeIndex| {
        let paths = dijkstra(&graph, node, None, |_| 1);

        let c1 = edge1
            .iter()
            .enumerate()
            .min_by_key(|(_, node)| paths[*node])
            .unwrap()
            .0;
        let c2 = edge2
            .iter()
            .enumerate()
            .min_by_key(|(_, node)| paths[*node])
            .unwrap()
            .0;

        (c1 as i64, c2 as i64)
    };

    let mut indices1 = get_indices(1.into());
    let mut indices2 = get_indices(2.into());
    let mut indices2026 = get_indices(2026.into());

    const POS1: (i64, i64) = (47, 30);
    const POS2: (i64, i64) = (29, 59);
    // const POS3: (i64, i64) = (56, 35);

    if indices1.0.abs_diff(indices2.0) != POS1.0.abs_diff(POS2.0) {
        // axes are swapped
        indices1 = (indices1.1, indices1.0);
        indices2 = (indices2.1, indices2.0);
        indices2026 = (indices2026.1, indices2026.0);
    }

    assert_eq!(indices1.0.abs_diff(indices2.0), POS1.0.abs_diff(POS2.0));
    assert_eq!(indices1.1.abs_diff(indices2.1), POS1.1.abs_diff(POS2.1));

    if (indices1.0 - indices2.0) != (POS1.0 - POS2.0) {
        // x axis is flipped
        indices1.0 *= -1;
        // indices2.0 *= -1;
        indices2026.0 *= -1;
    }

    if (indices1.1 - indices2.1) != (POS1.1 - POS2.1) {
        // y axis is flipped
        indices1.1 *= -1;
        // indices2.1 *= -1;
        indices2026.1 *= -1;
    }

    let pos2026 = (
        indices2026.0 - indices1.0 + POS1.0,
        indices2026.1 - indices1.1 + POS1.1,
    );

    Some(format!("{},{}", pos2026.0, pos2026.1))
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
