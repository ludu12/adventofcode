#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate

use crate::utils::grid;

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn process(input: &str, part2: bool) -> i64 {
    let map = grid(input);
    let mut squares = 0;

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
    #[ignore = "scaffold: paste the day 3 example and its expected answer"]
    fn part2() {
        assert_eq!(1, process("#...#
.....
.....
.....
#...#", true));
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
