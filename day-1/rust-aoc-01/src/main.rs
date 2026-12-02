use std::{collections::HashMap, fs::File, io::Read, path::Path};

const FILENAME: &str = "input";

fn read_file() -> String {
    let path = Path::new(FILENAME);
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) => panic!("{}", error),
    };

    let mut buf = String::new();
    let _ = file.read_to_string(&mut buf);

    buf
}

fn parse_input(buf: &String) -> Vec<i32> {
    return match buf
        .lines()
        .map(|line| line.trim().parse::<i32>())
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(data) => data,
        Err(error) => panic!("{}", error),
    };
}

fn create_hash_map(data: &Vec<i32>) -> HashMap<i32, i32> {
    let mut freq_map: HashMap<i32, i32> = HashMap::new();
    for &id in data {
        *freq_map.entry(id).or_insert(0) += 1;
    }

    freq_map
}

fn get_entries_tuple(freq_map: &HashMap<i32, i32>) -> Vec<(&i32, &i32)> {
    let mut entries: Vec<_> = freq_map.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1));

    entries
}

fn most_frequent(entries: &[(&i32, &i32)]) {
    let total: i32 = entries.iter().take(3).map(|&(&key, _)| key).product();
    println!("Multiplication of most frequent IDs: {}", total);
}

fn less_frequent(entries: &[(&i32, &i32)]) {
    let total: i32 = entries.iter().rev().take(3).map(|&(&key, _)| key).product();
    println!("Multiplication of less frequent IDs: {}", total);
}

fn main() {
    let buf = read_file();
    let data = parse_input(&buf);
    let freq_map = create_hash_map(&data);
    let entries = get_entries_tuple(&freq_map);

    // Part 1
    most_frequent(&entries);

    // Part 2
    less_frequent(&entries);
}
