#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use regex::Regex;
use log::log;
use crate::utils::{get_bounds, get_neighbors, grid, print_grid, Direction, Position};

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn test_pattern(test: &str, pattern: &Regex, len: usize, max_len: usize) -> bool {
    let mut repeated: String = test.repeat(max_len.div_ceil(len));
    repeated.truncate(max_len);

    pattern.is_match(&repeated)
}

fn find_instructions(line: &str) -> Option<i64> {
    let available = ['r', 'v', 'b', 'g', 'y', 'o'];
    let len = line.chars().count();

    // Build regex
    let escaped = regex::escape(line);
    let body = escaped.replace(r"\?", ".");
    let pattern = Regex::new(&format!(r"\A{body}\z")).unwrap();

    // let mut found = vec![];
    for i in 1..=len {
        let test = line.chars().take(i).collect::<String>();

        if test.contains('?') {
            let q_positions: Vec<usize> = test.match_indices('?').map(|(i, _)| i).collect();

            let base = available.len() as u64;
            let total = base.pow(q_positions.len() as u32);

            // Go through all possible combinations
            for mut n in 0..total {
                let mut chars: Vec<char> = test.chars().collect();

                for &pos in &q_positions {
                    let digit = (n % base) as usize;
                    n /= base;
                    chars[pos] = available[digit];
                    // println!("{:?}", chars)
                }

                let candidate: String = chars.iter().collect();
                if test_pattern(&candidate, &pattern, i, len) {
                    return Some(candidate.len()as i64);
                }
            }
        }
        else {
            if test_pattern(&test, &pattern, i, len) {
                return Some(test.len() as i64);
            }
        }
    }

    None
}

fn process(input: &str, part2: bool) -> i64 {

    if part2 {
        let cleaned = input.replace(['\n', '\r'], "");

        println!("cleaned: {}", cleaned);
        return find_instructions(&cleaned).unwrap_or(1);
    }

    input.lines().map(|line| {
        find_instructions(line).unwrap_or(1)
    }).sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(3, process("rgbrgbrgbr", false));
        assert_eq!(2, process("?rv", false));
        assert_eq!(5, process("o??v???y", false));
        assert_eq!(4, process("??bg?v??", false));
        assert_eq!(1, process("??b?????", false));
        assert_eq!(1, process("???", false));
        assert_eq!(16, process("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???", false));

    }

    #[test]
    fn part2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(16, process(input, true));
    }
}
