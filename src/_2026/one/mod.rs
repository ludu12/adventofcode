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
    let n = 1000; // 1000 is the max
    let mut histogram = vec![0i64; n];

    for x in input.lines() {
        let num = x.trim().parse::<usize>().unwrap();
        histogram[num] += 1;
    }

    let mut counts: Vec<(usize, i64)> = histogram
        .into_iter()
        .enumerate()
        .filter(|&(_, count)| count > 0)
        .collect();

    if part2 {
    counts.sort_by(|a, b| a.1.cmp(&b.1));
    }
    else {
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    }


    let first_three: [(usize, i64); 3] =
        counts[..3].try_into().expect("slice must be at least 3 elements");


    first_three.iter().fold(1usize, |acc, &(i, _)| acc * i) as i64
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(186276, process(input, false));
    }

    #[test]
    #[ignore = "scaffold: paste the day 1 example and its expected answer"]
    fn part2() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(193050, process(input, true));
    }
}
