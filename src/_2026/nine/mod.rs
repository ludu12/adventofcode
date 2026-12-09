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
    let mut candidates = shapes
        .into_iter()
        .filter(|(_, directions)| directions.iter().all(|&direction| available[direction]));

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

                    if x == 1 && y == 0 {
                        println!("position: {:?} --- {:?}", (x, y), neighbors);
                        print_grid(&grid);
                        break;
                    }

                    let p = infer_pipe(&neighbors);

                    println!("potential: {:?}", p);
                    // println!("position: {:?}", (x, y));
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

fn process(input: &str, part2: bool) -> i64 {
    let mut grid = grid(input);

    print_grid(&grid);
    fill_known_pipes(&mut grid);
    print_grid(&grid);

    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    // #[ignore = "scaffold: paste the day 9 example and its expected answer"]
    fn part1_easy() {
        assert_eq!(
            0,
            process(
                "....
.#..
....",
                false
            )
        );
    }

    #[test]
    fn part1() {
        assert_eq!(
            0,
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
