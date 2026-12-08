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

fn find(seed: &str, password_start: usize, password_length: usize, n: usize) -> String {
    let min_len = password_start + password_length;

    let start = n-1;
    let end = start + n;
    let append = &seed[start..end].chars().rev().collect::<String>();

    let new = seed.to_string() + append;

    if new.len() >= min_len {
        let password = &new[password_start-1..(password_start-1)+password_length];
        return password.to_string();
    }

    find(&new, password_start, password_length, n+1)
}

fn process(input: &str, part2: bool) -> String {
    let (seed, password_start, password_length) = parse_input(input);

    println!("Seed: {}", seed);
    println!("Password start: {}", password_start);
    println!("Password length: {}", password_length);

    if part2 {
        // find(seed, password_start + 100000000000000, password_length, 1)
        String::new()
    }
    else {
        find(seed, password_start, password_length, 1)
    }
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
    #[ignore = "scaffold: paste the day 8 example and its expected answer"]
    fn part2() {
        assert_eq!("edebcaac", process("Seed: abcde
Password start: 60
Password length: 8", true));
    }
}
