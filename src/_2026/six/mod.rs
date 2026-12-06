#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};
use std::collections::{HashMap, HashSet};
use std::collections::VecDeque;

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn find_at_dist(from: i64, dist: usize, neighbors: &HashMap<i64, Vec<i64>>) -> HashSet<i64> {
    assert!(neighbors.contains_key(&from), "starting node not found");
    let mut queue = VecDeque::from([(from, 0)]);
    let mut seen = HashSet::from([from]);
    let mut result = HashSet::new();

    while let Some((node, d)) = queue.pop_front() {
        if d == dist {
            result.insert(node);
            continue;
        }

        for &n in neighbors.get(&node).expect("neighbor node not found") {
            if seen.insert(n) {
                queue.push_back((n, d + 1));
            }
        }
    }

    result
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

fn process(input: &str, part2: bool) -> i64 {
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
        assert_eq!(6, process(input, false));
    }

    #[test]
    #[ignore = "scaffold: paste the day 6 example and its expected answer"]
    fn part2() {
        let input = "";
        assert_eq!(0, process(input, true));
    }
}
