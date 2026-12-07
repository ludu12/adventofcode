#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};
use std::collections::VecDeque;
use std::collections::{HashMap, HashSet};

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input);
    println!("Part1: {}", part1.to_string());
    let part2 = process_part2(input, 2026);
    println!("Part2: {}", part2.to_string());
}

fn distances_from(from: i64, nodes: &HashMap<i64, Vec<i64>>) -> HashMap<i64, usize> {
    assert!(nodes.contains_key(&from), "starting node not found");
    let mut distances = HashMap::from([(from, 0)]);
    let mut queue = VecDeque::from([from]);

    // BFS to find distances from a given node
    while let Some(node) = queue.pop_front() {
        let next_distance = distances[&node] + 1;
        for &neighbor in nodes.get(&node).expect("neighbor node not found") {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn find_at_dist(from: i64, dist: usize, neighbors: &HashMap<i64, Vec<i64>>) -> HashSet<i64> {
    distances_from(from, neighbors)
        .into_iter()
        .filter_map(|(node, distance)| (distance == dist).then_some(node))
        .collect()
}

fn parse_graph(input: &str) -> HashMap<i64, Vec<i64>> {
    let mut nodes: HashMap<i64, Vec<i64>> = HashMap::new();

    for line in input.lines() {
        let (source, connections) = line.split_once('-').expect("invalid graph line");
        let source = source.trim().parse::<i64>().unwrap();

        for connection in connections.split(',') {
            let target = connection.trim().parse::<i64>().unwrap();

            for (value, neighbor) in [(source, target), (target, source)] {
                let connections = nodes.entry(value).or_insert_with(|| Vec::new());

                if !connections.contains(&neighbor) {
                    connections.push(neighbor);
                }
            }
        }
    }
    nodes
}

fn process(input: &str) -> i64 {
    let nodes = parse_graph(input);

    let size = nodes.len().isqrt();

    // Potential centers
    let res = nodes
        .iter()
        .filter_map(|(n, neighbors)| (neighbors.len() == 2).then_some(*n)) // find corners
        .map(|n| find_at_dist(n, size - 1, &nodes)) // find potential centers (i.e. ones the correct dist away)
        .reduce(|a, b| a.intersection(&b).copied().collect()) // node that is all sets is center
        .unwrap();

    // Should only be one (?)
    assert_eq!(res.len(), 1);
    *res.iter().next().unwrap()
}

fn process_part2(input: &str, target: i64) -> &str {
    // let id1 = (47, 30);
    // let id2 = (29, 59);
    // let id3 = (56, 35);

    let id1 = (11, 20);
    let id2 = (10, 22);
    let id3 = (12, 20);

    let nodes = parse_graph(input);
    let size = nodes.len().isqrt();
    let edge = (size - 1) as i64;

    let corners = nodes
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id))
        .collect::<Vec<_>>();

    let a = corners[0];
    let from_a = distances_from(a, &nodes);

    // Find adjacent corners
    let b = corners.iter().copied().find(|corner| from_a.get(corner) == Some(&(edge as usize))).unwrap();
    let from_b = distances_from(b, &nodes);

    //
    let light_ids = [1,2,3,target];

    let coords: HashMap<i64, (i64, i64)> = light_ids.iter()
        .map(|&id| {
            let d1 = (*from_a.get(&id).unwrap()) as i64;
            let d2 = (*from_b.get(&id).unwrap()) as i64;

            // To get dist from any light use:
            // d₁ = x + y
            // d₂ = (N − 1 − x) + y
            // <--->
            // x = (d₁ − d₂ + N − 1) / 2
            // y = (d₁ + d₂ − (N − 1)) / 2
            (id, ((d1 - d2 + edge) / 2, (d1 + d2 - edge) / 2))
        }).collect();


    println!("Grid coordinates: {:?}", coords);

    ""
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(6, process(input));
    }

    #[test]
    fn part2() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!("12,22", process_part2(input, 7));
    }
}
