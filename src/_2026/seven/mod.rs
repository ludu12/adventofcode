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

// impl<'a> Rule<'a> {
//     fn subject(&self) -> &'a str {
//         match self {
//             Rule::At(name, ..) | Rule::From(name, ..) | Rule::Between(name, ..) => name,
//         }
//     }
// }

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
// fn locate<'a>(name: &'a str, rules: &HashMap<&'a str, &Rule<'a>>, memo: &mut HashMap<&'a str, (f64, f64)>) -> (f64, f64) {
//     if let Some(&coordinate) = memo.get(name) {
//         return coordinate;
//     }
//
//     let coordinate = match rules.get(name).unwrap_or_else(|| panic!("no rule for {name}")) {
//         Rule::At(_, x, y) => (*x, *y),
//         Rule::From(_, dx, dy, from) => {
//             let (x, y) = locate(from, rules, memo);
//             (x + dx, y + dy)
//         }
//         Rule::Between(_, a, b) => {
//             let (ax, ay) = locate(a, rules, memo);
//             let (bx, by) = locate(b, rules, memo);
//             ((ax + bx) / 2.0, (ay + by) / 2.0)
//         }
//     };
//
//     memo.insert(name, coordinate);
//     coordinate
// }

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

// Values this close to zero are treated as zero, to absorb floating-point noise.
const EPSILON: f64 = 1e-9;

// Step 1: among the unfinished rows, pick the one with the largest value in `col`.
// Choosing the biggest (instead of the first non-zero) keeps floating-point error small.
fn find_pivot(matrix: &[Vec<f64>], col: usize, first_unfinished_row: usize) -> Option<usize> {
    (first_unfinished_row..matrix.len())
        .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
        .filter(|&row| matrix[row][col].abs() > EPSILON)
}

// Step 3: divide the whole row so the value in `col` becomes exactly 1.
fn normalize_row(row: &mut [f64], col: usize) {
    let pivot_value = row[col];
    for value in row.iter_mut() {
        *value /= pivot_value;
    }
}

// Step 4: subtract the right multiple of the pivot row from every other row so `col` becomes 0 everywhere else.
fn eliminate_column(matrix: &mut [Vec<f64>], col: usize, pivot_row: usize) {
    let pivot = matrix[pivot_row].clone();
    for (r, row) in matrix.iter_mut().enumerate() {
        let factor = row[col];
        if r == pivot_row || factor.abs() < EPSILON {
            continue;
        }
        for (value, pivot_value) in row.iter_mut().zip(&pivot) {
            *value -= factor * pivot_value;
        }
    }
}


// https://www.youtube.com/watch?v=T2Gtt8WygiU
// Reduce the augmented matrix [ coefficients | x | y ] to reduced row echelon form (RREF), in place.
// Works one variable column at a time; when done, each solved variable has a row like
// [0 .. 1 .. 0 | x | y], i.e. its value is sitting in the right-hand-side columns.
// Returns, for each variable, the row holding its answer (None if the rules don't pin it down).
fn rref(matrix: &mut [Vec<f64>], num_vars: usize) -> Vec<Option<usize>> {
    let mut answer_rows = vec![None; num_vars];
    let mut next_row = 0; // rows above this already have their pivot

    for col in 0..num_vars {
        // Step 1: find a row that has this variable in it. If none, skip this variable.
        let Some(pivot_row) = find_pivot(matrix, col, next_row) else {
            continue;
        };

        // Step 2: move that row up into the next finished slot.
        matrix.swap(next_row, pivot_row);

        // Step 3: scale it so this variable's coefficient is 1.
        normalize_row(&mut matrix[next_row], col);

        // Step 4: clear this variable out of every other row.
        eliminate_column(matrix, col, next_row);

        answer_rows[col] = Some(next_row);
        next_row += 1;
    }

    answer_rows
}

fn process(input: &str, part2: bool) -> String {
    let (ids, rules) = parse_input(input);
    let num_vars = ids.len();
    let mut matrix = build_matrix(&ids, &rules);
    let answer_rows = rref(&mut matrix, num_vars);


    if part2 {
        // let num_vars = ids.len();
        let mut matrix = build_matrix(&ids, &rules);
        let answer_rows = rref(&mut matrix, num_vars);

        let row = answer_rows[ids["X"]].expect("X can't be determined from the rules");
        // Round to clean up floating-point noise like -4.9999999999.
        let (x, y) = (matrix[row][num_vars].round(), matrix[row][num_vars + 1].round());
        format!("{x},{y}")
    }
    else {
        // My initial thought was to use DFS:
        // let by_subject: HashMap<&str, &Rule> = rules.iter().map(|rule| (rule.subject(), rule)).collect();
        // let (x, y) = locate("SHOVEL", &by_subject, &mut HashMap::new());

        let row = answer_rows[ids["SHOVEL"]].expect("SHOVEL can't be determined from the rules");
        let (x, y) = (matrix[row][num_vars].round(), matrix[row][num_vars + 1].round());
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
C is 3,4 from SHOVEL
B is between A and X";
        assert_eq!("-5,-5", process(input, true));
    }
}
