#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

use std::collections::{HashSet, VecDeque};
use crate::utils::{get_bounds, get_cardinal_neighbors, get_neighbors, grid, print_grid, Direction, Position};

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn find_starting_points(grid: &Vec<Vec<char>>) -> Vec<(usize,usize)> {
    let mut positions = vec![];

    let (x, y) = get_bounds(grid);

    for i in 0..x {
        for j in 0..y {
            let char = grid[j][i];
            if char == 'S' {
                positions.push((i, j));
            }
        }
    }

    positions.to_vec()
}

fn find_shortest_path(start: (usize, usize), grid: &[Vec<char>]) -> Option<usize> {
    let mut visited = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);

    while let Some(((current_x, current_y), distance)) = queue.pop_front() {
        if grid[current_y][current_x] == '@' {
            return Some(distance);
        }

        for (dx, dy) in [(0isize, -1isize), (0, 1), (1, 0), (-1, 0)] {
            let Some(x) = current_x.checked_add_signed(dx) else {
                continue;
            };
            let Some(y) = current_y.checked_add_signed(dy) else {
                continue;
            };
            let char = grid[y][x];
            if !matches!(char, '.' | '@') {
                continue;
            }

            if visited.insert((x, y)) {
                queue.push_back(((x, y), distance + 1));
            }
        }
    }

    None
}

fn process(input: &str, part2: bool) -> i64 {
    let blocks: Vec<&str> = input.split("\n\n").collect();

    let grids = blocks.iter().map(|block| grid(block)).collect::<Vec<_>>();

    let grid1 = grids.get(0).unwrap();

    grids.iter().fold(1, |acc, grid| {
        let x = find_starting_points(grid).iter().fold(0, |acc, pos| acc + find_shortest_path(*pos, grid).unwrap());
        acc * x as i64
    })
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(48384, process("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################", false));
    }

    #[test]
    #[ignore = "scaffold: paste the day 10 example and its expected answer"]
    fn part2() {
        let input = "";
        assert_eq!(0, process(input, true));
    }
}
