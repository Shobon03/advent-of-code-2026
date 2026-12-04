use std::{char, collections::VecDeque, fs::File, io::Read, iter::repeat_n, panic, path::Path};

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

fn parse_input(buf: &String) -> Vec<char> {
    buf.trim_matches(['\r', '\n']).chars().collect()
}

fn count_steps(path: &Vec<char>) -> usize {
    let mut tracks_deque: VecDeque<char> = "roygbv".chars().into_iter().map(|x| x).collect();

    tracks_deque.rotate_left(1);

    let mut total_steps = 0;
    let mut count = 1;
    let mut idx = 0;

    while idx != path.len() {
        if Some(&path[idx]) != tracks_deque.front() {
            tracks_deque.rotate_left(1);
            count += 1;
        } else {
            tracks_deque.rotate_left(1);
            total_steps += count;
            count = 1;
            idx += 1;
        }
    }

    total_steps
}

fn get_longest_path(original_path: &Vec<char>) -> usize {
    // Longest optimal path r -> v -> v -> g -> y -> o
    let mut counts = [('r', 0), ('v', 0), ('b', 0), ('g', 0), ('y', 0), ('o', 0)];
    for &chr in original_path {
        if let Some(entry) = counts.iter_mut().find(|(ch, _)| *ch == chr) {
            entry.1 += 1;
        }
    }

    let new_path: Vec<char> = counts
        .into_iter()
        .flat_map(|(chr, total)| repeat_n(chr, total))
        .collect();

    count_steps(&new_path)
}

fn main() {
    let buf = read_file();
    let original_path = parse_input(&buf);

    // Part 1
    println!("Total steps: {}", count_steps(&original_path));

    // Part 2
    println!("Total steps: {}", get_longest_path(&original_path));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_steps() {
        assert_eq!(count_steps(&"roygbv".chars().collect()), 11);
        assert_eq!(count_steps(&"vbgyor".chars().collect()), 30);
        assert_eq!(count_steps(&"vvvvvv".chars().collect()), 35);
    }

    #[test]
    fn test_longest_step() {
        assert_eq!(get_longest_path(&"rybryb".chars().collect()), 32);
        assert_eq!(get_longest_path(&"vrvbvg".chars().collect()), 33);
        assert_eq!(get_longest_path(&"groovyyoyo".chars().collect()), 55);
        assert_eq!(
            get_longest_path(&"roygbvroygbvroygbv".chars().collect()),
            103
        );
    }
}
