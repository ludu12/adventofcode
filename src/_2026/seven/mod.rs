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

#[derive(Debug, PartialEq)]
struct Node<'a> {
    command: &'a str,
    coordinate: Option<(i64, i64)>,
}

fn parse(input: &str) -> HashMap<&str, Node<'_>> {
    input
        .lines()
        .map(|line| {
            let (name, command) = line.split_once(' ').expect("invalid line");
            let coordinate = command.strip_prefix("is at ").map(|xy| {
                let (x, y) = xy.split_once(',').expect("invalid coordinate");
                (x.parse().unwrap(), y.parse().unwrap())
            });
            (name, Node { command, coordinate })
        })
        .collect()
}

// DFS: return a known coordinate, otherwise resolve the command's dependencies and cache the result.
fn locate<'a>(name: &str, nodes: &mut HashMap<&'a str, Node<'a>>) -> (i64, i64) {
    let node = nodes.get(name).unwrap_or_else(|| panic!("unknown node {name}"));
    if let Some(coordinate) = node.coordinate {
        return coordinate;
    }
    let command = node.command;


    // resolve the coordinate recursively

    // is between E and B
    let coordinate = if let Some(rest) = command.strip_prefix("is between ") {
        let (a, b) = rest.split_once(" and ").expect("invalid between");
        let (ax, ay) = locate(a, nodes);
        let (bx, by) = locate(b, nodes);

        ((ax + bx) / 2, (ay + by) / 2)

        // B is +17,-161 from A
    } else if let Some((offset, from)) = command.strip_prefix("is ").and_then(|r| r.split_once(" from ")) {
        let (dx, dy) = offset.split_once(',').expect("invalid offset");
        let (x, y) = locate(from, nodes);

        (x + dx.parse::<i64>().unwrap(), y + dy.parse::<i64>().unwrap())
    } else {
        panic!("unknown command for {name}: {command}");
    };

    // update the coordinate for future use
    nodes.get_mut(name).unwrap().coordinate = Some(coordinate);

    coordinate
}

fn process(input: &str, part2: bool) -> String {
    let mut nodes = parse(input);

    println!("{:?}", nodes);

    let x = locate("SHOVEL", &mut nodes);
    format!("{},{}", x.0, x.1)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!("10185,13797", process(input, false));
    }

    #[test]
    #[ignore = "scaffold: paste the day 7 example and its expected answer"]
    fn part2() {
        let input = "";
        assert_eq!("", process(input, true));
    }
}
