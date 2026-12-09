#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use crate::utils::{get_bounds, get_cardinal_neighbors, grid, print_grid};

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

// Neighbor indices
// [N, S, E, W]
fn infer_pipe(neighbors: &[char]) -> Option<char> {
    let available = [
        matches!(neighbors[0], '.' | '|' | 'F' | '7'), // Going North
        matches!(neighbors[1], '.' | '|' | 'L' | 'J'), // Going South
        matches!(neighbors[2], '.' | '-' | '7' | 'J'), // Going East
        matches!(neighbors[3], '.' | '-' | 'F' | 'L'), // Going West
    ];
    let shapes = [
        ('|', [0, 1]), // N - S
        ('-', [2, 3]), // E - W
        ('L', [0, 2]), // N - E
        ('J', [0, 3]), // N - W
        ('7', [1, 3]), // S - W
        ('F', [1, 2]), // S - E
    ];

    let required: Vec<usize> = available
        .iter()
        .enumerate()
        .filter_map(|(direction, &can_connect)| {
            (can_connect && neighbors[direction] != '.').then_some(direction)
        })
        .collect();

    // print!("\trequired: {:?}\n", required);

    let mut candidates = shapes.into_iter().filter(|(_, directions)| {
        directions.iter().all(|&direction| available[direction])
            && required
                .iter()
                .all(|direction| directions.contains(direction))
    });

    let first = candidates.next()?;
    if candidates.next().is_none() {
        Some(first.0)
    } else {
        None
    }
}

fn fill_known_pipes(grid: &mut Vec<Vec<char>>) {
    let (max_x, max_y) = get_bounds(grid);

    loop {
        let mut changed = false;
        for y in 0..max_y {
            for x in 0..max_x {
                if grid[y][x] == '.' {
                    let neighbors = get_cardinal_neighbors(grid, x, y, '#');

                    let p = infer_pipe(&neighbors);

                    if let Some(pipe) = p {
                        grid[y][x] = pipe;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn calc_pipes(grid: &Vec<Vec<char>>) -> i64 {
    let (max_x, max_y) = get_bounds(grid);

    // println!("max_x: {}, max_y: {}", max_x, max_y);

    let mut value = 0;
    for y in 0..max_y {
        for x in 0..max_x {
            let c = grid[y][x];

            let position_factor = 1 + (y+ 1000*x) as i64;

            let i = match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                '.' | '#' => 0,
                _ => panic!("unknown: {}", c),
            };
            let v = i * position_factor;

            // println!("position: {:?} {} --- {} * {} = {}", (x, y),c, i, position_factor, v);
            value += v;
        }
    }
    value
}

fn process(input: &str, part2: bool) -> i64 {
    let mut grid = grid(input);

    fill_known_pipes(&mut grid);
    // print_grid(&grid);
    calc_pipes(&grid)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_calc() {
        assert_eq!(
            50104,
            calc_pipes(
                &grid("F-7
|#|
L-J")
            )
        );
    }

    #[test]
    fn part1_tiny() {
        assert_eq!(
            50104,
            process(
                "F-7
|#|
L-J",
                false
            )
        );
    }

    #[test]
    fn part1() {
        assert_eq!(
            290521,
            process(
                "...#..
......
F...F.
L..7..
......
...#..",
                false
            )
        );
    }

    #[test]
    #[ignore = "scaffold: paste the day 9 example and its expected answer"]
    fn part2() {
        let input = "";
        assert_eq!(0, process(input, true));
    }
}
