#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};
use itertools::Itertools;
use regex::Replacer;
use std::arch::aarch64::vfmlal_low_f16;
use std::collections::{HashSet, VecDeque};
use std::fmt::format;

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

// [0->2] [bksp] [4] [oct] [1->9] [/2] [*8] [*5] [9]
// [9] [*9] [/2] [1->9] [oct] [bksp]
fn execute(val: &str, cmd: &str) -> String {
    let num = val.parse::<u32>().unwrap();

    let x = match cmd {
        "[0->2]" => val.replace("0", "2"),
        "[bksp]" => {
            let mut result = val.to_owned();
            result.pop();
            if result.is_empty() {
                result = "0".to_string();
            }
            result
        }
        "[4]" => {
            if num == 0 {
                "4".to_string()
            } else {
                format!("{val}4")
            }
        }
        "[oct]" => format!("{num:o}"),
        "[1->9]" => val.replace("1", "9"),
        "[/2]" => (num / 2).to_string(),
        "[*8]" => (num * 8).to_string(),
        "[*5]" => (num * 5).to_string(),
        "[*9]" => (num * 9).to_string(),
        "[9]" => {
            if num == 0 {
                "9".to_string()
            } else {
                format!("{val}9")
            }
        }
        _ => panic!("Unknown command: {}", cmd),
    };

    // println!("{} {} = {}", val, cmd, x);
    x
}

fn execute_all(val: &str, items: &[&str]) -> String {
    match items.split_first() {
        None => val.to_owned(),
        Some((first, rest)) => {
            let next = execute(val, first);
            execute_all(&next, rest)
        }
    }
}

fn process(input: &str, part2: bool) -> i64 {
    let commands = input.split_whitespace().collect::<Vec<&str>>();

    let mut results = HashSet::from([]);

    if part2 {
        let mut queue: VecDeque<String> = VecDeque::new();
        queue.push_back("0".to_owned());

        while let Some(state) = queue.pop_front() {
            for cmd in commands.iter() {
                let next_state = execute(&state, cmd);
                let num = next_state.parse::<i64>().unwrap();

                if num < 10000 && results.insert(num) {
                    queue.push_back(next_state);
                }
            }
        }
    } else {
        for i in 1..=3 {
            for combo in std::iter::repeat(commands.iter().copied())
                .take(i)
                .multi_cartesian_product()
            {
                let initial = "0";
                // println!("{:?}", combo);
                let x = execute_all(initial, &combo);
                // println!("{:?}", x);

                let num = x.parse::<i64>().unwrap();

                results.insert(num);
            }
        }
    }
    results.iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(4268, process("[9] [*9] [/2] [1->9] [oct] [bksp]", false));
    }

    #[test]
    fn part2() {
        assert_eq!(35332647, process("[9] [*9] [/2] [1->9] [oct] [bksp]", true));
    }
}
