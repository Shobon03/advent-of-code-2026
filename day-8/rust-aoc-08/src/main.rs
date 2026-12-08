use std::{fs::File, io::Read, panic, path::Path};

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

fn parse_input(buf: &str) -> (&str, usize, usize) {
    let lines: Vec<&str> = buf
        .lines()
        .map(|line| {
            let (_, val) = line
                .split_once(":")
                .unwrap_or_else(|| panic!("could not parse line: {}", line));
            val.trim()
        })
        .collect();

    let seed = lines[0];
    let start = lines[1]
        .parse::<usize>()
        .unwrap_or_else(|_| panic!("could not parse password start: {}", lines[1]));
    let length = lines[2]
        .parse::<usize>()
        .unwrap_or_else(|_| panic!("could not parse password length: {}", lines[2]));

    (seed, start, length)
}

fn char_at(seed: &[u8], mut pos: u64) -> char {
    let l = seed.len() as u64;

    while pos >= l {
        let d = pos - l;
        let n = ((((1 + 8 * d as u128).isqrt() - 1) / 2) + 1) as u64;
        let offset = d - (n - 1) * n / 2;

        pos = (2 * n - 2) - offset;
    }

    seed[pos as usize] as char
}

fn get_password_from_seed(seed: &str, start: usize, length: usize) -> String {
    let bytes = seed.as_bytes();

    (0..length)
        .map(|i| char_at(bytes, (start - 1 + i) as u64))
        .collect()
}

fn main() {
    let buf = read_file();
    let (seed, start, length) = parse_input(&buf);

    // Part 1
    println!(
        "Password 1: {}",
        get_password_from_seed(seed, start, length)
    );

    // Part 2
    let start = start + 100_000_000_000_000;
    println!(
        "Password 2: {}",
        get_password_from_seed(seed, start, length)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_password_from_string() {
        let input = "Seed: abcde
            Password start: 60
            Password length: 8";
        let (seed, start, length) = parse_input(&input);

        assert_eq!(get_password_from_seed(seed, start, length), "dceacbed");
    }

    #[test]
    fn test_get_password_from_string_at_position() {
        let input = "Seed: abcde
            Password start: 60
            Password length: 8";
        let (seed, start, length) = parse_input(&input);

        let start = start + 100_000_000_000_000;
        assert_eq!(get_password_from_seed(seed, start, length), "edebcaac");
    }
}
