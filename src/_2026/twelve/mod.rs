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

fn process(input: &str, part2: bool) -> i64 {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    #[ignore = "scaffold: paste the day 12 example and its expected answer"]
    fn part1() {
        let input = "";
        assert_eq!(0, process(input, false));
    }

    #[test]
    #[ignore = "scaffold: paste the day 12 example and its expected answer"]
    fn part2() {
        let input = "";
        assert_eq!(0, process(input, true));
    }
}
