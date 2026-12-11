#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn check(val: i64, comp: &str, n2: i64) -> bool {
    match comp {
        "<" => val < n2,
        ">" => val > n2,
        _ => panic!("Unexpected comparison operator: {comp}"),
    }
}

fn compute(val: i64, sign: &str, n1: i64) -> i64 {
    match sign {
        "-" => val - n1,
        "+" => val + n1,
        _ => panic!("Unexpected compute operator: {sign}"),
    }
}

fn process(input: &str, part2: bool) -> i64 {

    let mut acc = 2026;

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.as_slice() {
            // "acc = acc +/- n if n </> 460"
            ["acc", "=", "acc", op, n1, "if", "acc", comp, n2] => {
                if check(acc, comp, n2.parse().unwrap()) {
                    acc = compute(acc, op, n1.parse().unwrap());
                }
            }
            // "acc = n +/- acc if n </> 460"
            ["acc", "=", n1, op, "acc", "if", "acc", comp, n2] => {
                if check(acc, comp, n2.parse().unwrap()) {
                    acc = compute(n1.parse().unwrap(), op, acc);
                }
            }
            // "acc = acc +/- n"
            ["acc", "=", "acc", op, n1] => {
                acc = compute(acc, op, n1.parse().unwrap());
            }
            // "acc = n +/- acc"
            ["acc", "=", n1, op, "acc"] => {
                acc = compute(n1.parse().unwrap(), op, acc);
            }
            _ => panic!("Unexpected line format: {line}"),
        }
    }

    acc
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!(3545, process(input, false));
    }

    #[test]
    fn part2() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!(40, process(input, true));
    }
}
