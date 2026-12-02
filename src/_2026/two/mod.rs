#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};
use itertools::Itertools;
use std::collections::HashMap;

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn map_char(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid input"),
    }
}

fn distance(a: char, b: char) -> i64 {
    let mut diff = map_char(b) - map_char(a);
    if diff <= 0 {
        diff += 6;
    }
    return diff;
}

fn process(input: &str, part2: bool) -> i64 {
    let mut cur = 'r';

    let mut chars: Vec<char> = vec![];

    if part2 {
        let bag: Vec<char> = input.chars().collect();

        let mut counts: HashMap<char, usize> = HashMap::new();

        for c in bag {
            *counts.entry(c).or_insert(0) += 1;
        }

        ['r', 'v', 'b', 'g', 'y', 'o'].into_iter().for_each(|c| {
            for _ in 0..*counts.entry(c).or_insert(0) {
                chars.push(c);
            }
        })
    } else {
        chars = input.chars().collect();
    }

    chars
        .into_iter()
        .map(|c| {
            let dist = distance(cur, c);
            cur = c;
            dist
        })
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    #[ignore = "scaffold: paste the day 2 example and its expected answer"]
    fn part1() {
        assert_eq!(16, process("obbvb", false));
        assert_eq!(11, process("roygbv", false));
        assert_eq!(30, process("vbgyor", false));
        assert_eq!(35, process("vvvvvv", false));
    }

    #[test]
    #[ignore = "scaffold: paste the day 2 example and its expected answer"]
    fn part2() {
        assert_eq!(32, process("rybryb", true));
        assert_eq!(33, process("rvvvbg", true));
        assert_eq!(55, process("groovyyoyo", true));
        assert_eq!(103, process("roygbvroygbvroygbv", true));
    }
}
