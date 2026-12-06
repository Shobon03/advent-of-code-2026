use std::{collections::HashSet, fs::File, io::Read, path::Path};

const FILENAME: &str = "input";

fn read_file() -> String {
    let path = Path::new(FILENAME);
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) => panic!("{}", error),
    };

    let mut buf = String::new();
    file.read_to_string(&mut buf).expect("could not read file");

    buf
}

fn parse_input(buf: &str) -> Vec<&str> {
    let line = buf.lines().next().expect("could not read file");
    line.split_whitespace()
        .map(|s| s.trim_matches(['[', ']']))
        .collect()
}

fn parse_command(command: &str, num: &mut usize) -> usize {
    if command.is_empty() {
        return 0;
    }

    let is_append = command.bytes().all(|b| b.is_ascii_digit());
    let is_multiplication = command.contains("*");
    let is_division = command.contains("/");
    let is_swap = command.contains("->");
    let is_oct = command.eq("oct");
    let is_bksp = command.eq("bksp");

    if is_append {
        if let Ok(val) = command.parse::<usize>() {
            let shift = 10_usize.pow(command.len() as u32);
            *num = *num * shift + val;
        }
    }

    if is_multiplication {
        if let Ok(digits) = command[1..].parse::<usize>() {
            *num *= digits;
        }
    }

    if is_division {
        if let Ok(digits) = command[1..].parse::<usize>() {
            if digits != 0 {
                *num /= digits;
            }
        }
    }

    if is_swap {
        if let Some((from, to)) = command.split_once("->") {
            if let Ok(swapped) = num.to_string().replace(from, to).parse::<usize>() {
                *num = swapped;
            }
        }
    }

    if is_oct {
        if let Ok(oct) = format!("{num:o}").parse::<usize>() {
            *num = oct;
        }
    }

    if is_bksp {
        *num /= 10;
    }

    *num
}

fn expand_possible_combinations(commands: &Vec<&str>) -> usize {
    let mut visited: HashSet<usize> = HashSet::from([0]);
    let mut frontier: HashSet<usize> = HashSet::from([0]);

    visited.insert(0);
    frontier.insert(0);

    for _ in 0..3 {
        let mut next_frontier = HashSet::new();

        for num in frontier {
            for &command in commands {
                let mut next_num = num;
                parse_command(command, &mut next_num);

                if visited.insert(next_num) {
                    next_frontier.insert(next_num);
                }
            }
        }

        frontier = next_frontier;
    }

    visited.iter().sum()
}

fn expand_possible_combinations_four_digits(commands: &Vec<&str>) -> usize {
    let mut visited: HashSet<usize> = HashSet::from([0]);
    let mut frontier: HashSet<usize> = HashSet::from([0]);

    visited.insert(0);
    frontier.insert(0);

    while !frontier.is_empty() {
        let mut next_frontier = HashSet::new();

        for num in frontier {
            for &command in commands {
                let mut next_num = num;
                parse_command(command, &mut next_num);

                if next_num <= 9999 && visited.insert(next_num) {
                    next_frontier.insert(next_num);
                }
            }
        }

        frontier = next_frontier;
    }

    visited.iter().sum()
}

fn main() {
    let buf = read_file();
    let data = parse_input(&buf);

    // Part 1
    println!("Total: {}", expand_possible_combinations(&data));

    // Part 2
    println!("Total: {}", expand_possible_combinations_four_digits(&data));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_commands() {
        let data = parse_input("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let mut num = 0;

        assert_eq!(parse_command(data[0], &mut num), 9);
        assert_eq!(parse_command(data[1], &mut num), 81);
        assert_eq!(parse_command(data[3], &mut num), 89);
        assert_eq!(parse_command(data[2], &mut num), 44);
        assert_eq!(parse_command(data[4], &mut num), 54);
        assert_eq!(parse_command(data[5], &mut num), 5);
        assert_eq!(parse_command(data[0], &mut num), 59);
        assert_eq!(parse_command(data[5], &mut num), 5);
    }

    #[test]
    fn test_expand_possible_combinations() {
        let data = parse_input("[9]");
        assert_eq!(expand_possible_combinations(&data), 1107);

        let data = parse_input("[9] [*9]");
        assert_eq!(expand_possible_combinations(&data), 3627);
    }

    #[test]
    fn test_expand_possible_combinations_four_digits() {
        let data = parse_input("[9]");
        assert_eq!(expand_possible_combinations_four_digits(&data), 11106);

        let data = parse_input("[9] [*9]");
        assert_eq!(expand_possible_combinations_four_digits(&data), 68985);
    }
}
