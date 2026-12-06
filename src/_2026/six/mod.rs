#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};
use std::collections::HashMap;

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

#[derive(Debug)]
struct Node {
    value: i64,
    connections: Vec<i64>,
}

// Find the node with the most connections
fn process(input: &str, part2: bool) -> i64 {
    let mut nodes: HashMap<i64, Node> = HashMap::new();

    for line in input.lines() {
        let (source, connections) = line.split_once('-').expect("invalid graph line");
        let source = source.trim().parse::<i64>().unwrap();

        for connection in connections.split(',') {
            let target = connection.trim().parse::<i64>().unwrap();

            for (value, neighbor) in [(source, target), (target, source)] {
                let node = nodes.entry(value).or_insert_with(|| Node {
                    value,
                    connections: Vec::new(),
                });
                if !node.connections.contains(&neighbor) {
                    node.connections.push(neighbor);
                }
            }
        }
    }

    let mut nodes: Vec<Node> = nodes.into_values().collect();
    nodes.sort_unstable_by_key(|node| std::cmp::Reverse(node.connections.len()));

    nodes.first().expect("graph has no nodes").value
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
