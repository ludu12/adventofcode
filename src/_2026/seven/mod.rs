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
enum Rule<'a> {
    At(&'a str, f64, f64),
    From(&'a str, f64, f64, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Rule<'a> {
    fn subject(&self) -> &'a str {
        match self {
            Rule::At(name, ..) | Rule::From(name, ..) | Rule::Between(name, ..) => name,
        }
    }
}

fn parse_coords(s: &str) -> (f64, f64) {
    let (x, y) = s.split_once(',').expect("invalid coordinate");
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse_input<'a>(input: &'a str) -> (HashMap<&'a str, usize>, Vec<Rule<'a>>) {
    let mut ids = HashMap::new();
    let mut get_id = |name: &'a str| {
        let next_id = ids.len();
        *ids.entry(name).or_insert(next_id)
    };

    let mut rules = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.as_slice() {
            // "<X> is at <x>,<y>"
            [x, "is", "at", coords] => {
                get_id(x);
                let (cx, cy) = parse_coords(coords);
                rules.push(Rule::At(x, cx, cy));
            }
            // "<Y> is <dx>,<dy> from <X>"
            [y, "is", coords, "from", x] => {
                get_id(y);
                get_id(x);
                let (dx, dy) = parse_coords(coords);
                rules.push(Rule::From(y, dx, dy, x));
            }
            // "<Z> is between <X> and <Y>"
            [z, "is", "between", x, "and", y] => {
                get_id(z);
                get_id(x);
                get_id(y);
                rules.push(Rule::Between(z, x, y));
            }
            _ => panic!("Unexpected line format: {line}"),
        }
    }

    (ids, rules)
}

// Part1 DFS: each name is the subject of exactly one rule, so follow its dependencies and memoize the result.
fn locate<'a>(name: &'a str, rules: &HashMap<&'a str, &Rule<'a>>, memo: &mut HashMap<&'a str, (f64, f64)>) -> (f64, f64) {
    if let Some(&coordinate) = memo.get(name) {
        return coordinate;
    }

    let coordinate = match rules.get(name).unwrap_or_else(|| panic!("no rule for {name}")) {
        Rule::At(_, x, y) => (*x, *y),
        Rule::From(_, dx, dy, from) => {
            let (x, y) = locate(from, rules, memo);
            (x + dx, y + dy)
        }
        Rule::Between(_, a, b) => {
            let (ax, ay) = locate(a, rules, memo);
            let (bx, by) = locate(b, rules, memo);
            ((ax + bx) / 2.0, (ay + by) / 2.0)
        }
    };

    memo.insert(name, coordinate);
    coordinate
}

// One row per rule, one column per name (by id), plus two right-hand-side columns: [ coefficients | x | y ].
// x and y never mix, so both axes share the same coefficients and get solved by a single reduction.
fn build_matrix(ids: &HashMap<&str, usize>, rules: &[Rule]) -> Vec<Vec<f64>> {
    let n = ids.len();
    rules
        .iter()
        .map(|rule| {
            let mut row = vec![0.0; n + 2];
            match rule {
                // z = (cx, cy)
                Rule::At(z, cx, cy) => {
                    row[ids[z]] += 1.0;
                    row[n] = *cx;
                    row[n + 1] = *cy;
                }
                // y - x = (dx, dy)
                Rule::From(y, dx, dy, x) => {
                    row[ids[y]] += 1.0;
                    row[ids[x]] -= 1.0;
                    row[n] = *dx;
                    row[n + 1] = *dy;
                }
                // 2z - x - y = 0
                Rule::Between(z, x, y) => {
                    row[ids[z]] += 2.0;
                    row[ids[x]] -= 1.0;
                    row[ids[y]] -= 1.0;
                }
            }
            row
        })
        .collect()
}

fn process(input: &str, part2: bool) -> String {
    let (ids, rules) = parse_input(input);

    if part2 {
        println!("{:?}", ids);
        for row in build_matrix(&ids, &rules) {
            println!("{:?}", row);
        }
        // let (x, y) = locate("X", &by_subject, &mut HashMap::new());
        // format!("{x},{y}")
        format!("")
    }
    else {
        let by_subject: HashMap<&str, &Rule> = rules.iter().map(|rule| (rule.subject(), rule)).collect();
        let (x, y) = locate("SHOVEL", &by_subject, &mut HashMap::new());
        format!("{x},{y}")
    }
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
    fn part2() {
        let input = "A is at 0,0
A is between SHOVEL and X
SHOVEL is 10,10 from X
B is 3,4 from SHOVEL";
        assert_eq!("-5,-5", process(input, true));
    }
}
