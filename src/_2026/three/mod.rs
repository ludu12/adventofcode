#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate

use crate::utils::{get_bounds, grid};

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn is_valid(x: isize, y: isize, width: usize, height: usize) -> bool {
    if x < 0 || y < 0 || x >= width as isize || y >= height as isize {
        return false;
    }
    true
}

fn process(input: &str, part2: bool) -> i64 {
    let map = grid(input);
    let mut squares = 0;

    if part2 {
        let (width, height) = get_bounds(&map);
        let cells: Vec<char> = map.iter().flatten().copied().collect();
        let length = cells.len();

        for (index, &cell) in cells.iter().enumerate() {
            let orig_x = index % width; // column
            let orig_y = index / width; // row

            if cell != '#' {
                continue;
            }

            for i in index..length {
                if index == i {
                    continue;
                }
                let y1 = i / width; // row
                let x1 = i % width; // column

                if cells[i] != '#' {
                    continue;
                }

                let dy = y1 as isize - orig_y as isize;
                let dx = x1 as isize - orig_x as isize;

                // Don't go backwards
                if dx <= 0 {
                    continue;
                }

                let y2 = orig_y as isize + dx;
                let x2 = orig_x as isize - dy;

                let y3 = y2 + dy;
                let x3 = x2 + dx;

                // orig_x, orig_y, x1, y1, x2, y2, x3, y3 form a square, are they all "#"?
                // we already know orig_x, orig_y and x1, y1 are "#"

                if is_valid(x2, y2, width, height) && is_valid(x3, y3, width, height) && map[y2 as usize][x2 as usize] == '#' && map[y3 as usize][x3 as usize] == '#' {
                    squares += 1;
                    //
                    // let mut x_sides = [orig_x, x1, x2 as usize, x3 as usize];
                    // x_sides.sort();
                    // let mut y_sides = [orig_y, y1, y2 as usize, y3 as usize];
                    // y_sides.sort();

                    // println!("{:?} {:?}", x_sides, y_sides);
                    // println!("({} {}), ({} {}), ({} {}), ({} {}) --- [{}, {}]", orig_x, orig_y, x1, y1, x2, y2, x3, y3, dx, dy);
                }
            }
        }
        return squares;
    }

    for (y, row) in map.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell != '#' {
                continue;
            }

            let max_side = (row.len() - x - 1).min(map.len() - y - 1);
            for side in 1..=max_side {
                let bottom = &map[y + side];
                if row[x + side] == '#'
                    && bottom.get(x) == Some(&'#')
                    && bottom.get(x + side) == Some(&'#')
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(0, process("", false));
        assert_eq!(0, process("###", false));
        assert_eq!(0, process("#\n#\n#", false));
        assert_eq!(0, process("#.#\n#.#", false));
        assert_eq!(0, process("##\n#.", false));
        assert_eq!(1, process("##..\n##..", false));
        assert_eq!(
            2,
            process(
                "#..#
.##.
.##.
#..#",
                false
            )
        );

        assert_eq!(
            2,
            process(
                "#...#
.....
..#.#
.....
#.#.#",
                false
            )
        );

        assert_eq!(
            2,
            process(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                false
            )
        );

        assert_eq!(
            2,
            process(
                ".##..
.##.#
.....
#.##.
..##.",
                false
            )
        );

        assert_eq!(
            5,
            process(
                "#.#.#
.....
#.#.#
.....
#.#.#",
                false
            )
        );

        assert_eq!(
            30,
            process(
                "#####
#####
#####
#####
#####",
                false
            )
        );
    }

    #[test]
    fn part2() {
        assert_eq!(1, process("#...#
.....
.....
.....
#...#", true));
        assert_eq!(1, process(".#...
....#
.....
#....
...#.", true));
        assert_eq!(1, process("..#..
.....
#...#
.....
..#..", true));
        assert_eq!(1, process("....#..
.......
#......
.......
......#
.......
..#....", true));
        assert_eq!(6, process("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", true));
        assert_eq!(6, process("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..", true));

        assert_eq!(5, process("#.###
.##.#
##.##
.#.#.
.##.#", true));

        assert_eq!(196, process("#######
#######
#######
#######
#######
#######
#######", true));

    }
}
