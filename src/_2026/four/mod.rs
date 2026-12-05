#![allow(unused_variables)] // Disables unused_variables warnings for the entire crate
#![allow(unused_imports)]

pub fn run() {
    let input = include_str!("input.txt");
    let part1 = process(input, false);
    println!("Part1: {}", part1.to_string());
    let part2 = process(input, true);
    println!("Part2: {}", part2.to_string());
}

fn find_instructions(line: &str) -> Option<i64> {
    let chars: Vec<char> = line.chars().collect();

    for period in 1..=chars.len() {
        let mut slots = vec!['?'; period];

        // Go the other way, assume we have a valid instruction and break when we find out otherwise
        let mut valid = true;

        // println!("Trying period: {}", period);

        for (i, &character) in chars.iter().enumerate() {
            // println!("\tchar: {} --- {:?}", character, slots);
            if character == '?' {
                continue;
            }

            let slot_index = i % period;
            let existing = slots[slot_index];

            if existing != '?' && existing != character {
                valid = false;
                // println!("\t\t{} - {} INVALID", existing, character);
                // println!("\t\t\tInvalid: {:?} {} {} {}", slots, slot_index, existing, character);
                break;
            }
            else{
                // println!("\t\t{} - {}", existing, character);
            }

            slots[slot_index] = character;
        }

        if valid {
            return Some(period as i64);
        }
    }

    None
}

fn process(input: &str, part2: bool) -> i64 {

    if part2 {
        let cleaned = input.replace(['\n', '\r'], "");

        // println!("cleaned: {}", cleaned);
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
