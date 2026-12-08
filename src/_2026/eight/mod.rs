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

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .and_then(|line| line.strip_prefix("Seed: "))
        .expect("missing seed");
    let password_start = lines
        .next()
        .and_then(|line| line.strip_prefix("Password start: "))
        .expect("missing password start")
        .parse()
        .expect("invalid password start");
    let password_length = lines
        .next()
        .and_then(|line| line.strip_prefix("Password length: "))
        .expect("missing password length")
        .parse()
        .expect("invalid password length");

    (seed, password_start, password_length)
}

// Part 1 initial dumb way
// fn find_dumb(seed: &str, password_start: usize, password_length: usize, n: usize) -> String {
//     let min_len = password_start + password_length;
//
//     let start = n-1;
//     let end = start + n;
//     let append = &seed[start..end].chars().rev().collect::<String>();
//
//     let new = seed.to_string() + append;
//
//     if new.len() >= min_len {
//         let password = &new[password_start-1..(password_start-1)+password_length];
//         return password.to_string();
//     }
//
//     find_dumb(&new, password_start, password_length, n+1)
// }

fn character_at(seed: &[char], mut position: u128) -> char {
    let seed_len = seed.len() as u128;

    while position >= seed_len {
        // Find the first round whose output includes this position using binary search.
        let mut low = 1;
        let mut high = position;

        while low < high {
            let mid = low + (high - low) / 2;

            if seed_len + mid * (mid + 1) / 2 > position {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        let n = low;
        let block_start = seed_len + n * (n - 1) / 2;
        let offset = position - block_start;

        // Round n appends seed[n-1..2*n-1] in reverse.
        position = 2 * n - 2 - offset;
    }

    seed[position as usize]
}

fn find(seed: &str, password_start: usize, password_length: usize) -> String {
    let start = (password_start - 1) as u128;
    let chars = seed.chars().collect::<Vec<_>>();

    (0..password_length)
        .map(|offset| {
            character_at(&chars, start + offset as u128)
        })
        .collect()
}

fn process(input: &str, part2: bool) -> String {
    let (seed, password_start, password_length) = parse_input(input);

    // find_dumb(seed, password_start, password_length, 1)

    let start = if part2 {
        password_start
            .checked_add(100_000_000_000_000)
            .expect("password start is too large")
    } else {
        password_start
    };

    find(seed, start, password_length)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(
            "dceacbed",
            process(
                "Seed: abcde
Password start: 60
Password length: 8",
                false
            )
        );
    }

    #[test]
    fn part2() {
        assert_eq!("edebcaac", process("Seed: abcde
Password start: 60
Password length: 8", true));
    }
}
