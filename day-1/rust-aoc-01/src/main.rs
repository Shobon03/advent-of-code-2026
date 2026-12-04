use std::{collections::HashMap, fs::File, io::Read, path::Path};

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

fn most_frequent(entries: &[(&i32, &i32)]) -> i32 {
    entries.iter().take(3).map(|&(&key, _)| key).product()
}

fn less_frequent(entries: &[(&i32, &i32)]) -> i32 {
    entries.iter().rev().take(3).map(|&(&key, _)| key).product()
}

fn main() {
    let buf = read_file();
    let data = parse_input(&buf);
    let freq_map = create_hash_map(&data);
    let entries = get_entries_tuple(&freq_map);

    // Part 1
    println!("Total: {}", most_frequent(&entries));

    // Part 2
    println!("Total: {}", less_frequent(&entries));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_freq_map() -> HashMap<i32, i32> {
        create_hash_map(&vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ])
    }

    #[test]
    fn test_most_frequent_ids() {
        let freq_map = sample_freq_map();
        let entries = get_entries_tuple(&freq_map);
        assert_eq!(most_frequent(&entries), 186276);
    }

    #[test]
    fn test_less_frequent_ids() {
        let freq_map = sample_freq_map();
        let entries = get_entries_tuple(&freq_map);
        assert_eq!(less_frequent(&entries), 193050);
    }
}
