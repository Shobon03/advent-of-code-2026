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

    return buf;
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
    let entries: Vec<(&i32, &i32)> = freq_map.iter().collect();
    return entries;
}

fn most_frequent(entries: &Vec<(&i32, &i32)>) {
    let mut to_desc = entries.clone();
    to_desc.sort_by(|a, b| b.1.cmp(a.1));

    let most_frequent_nums: Vec<i32> = to_desc.into_iter().take(3).map(|(&key, _)| key).collect();

    let mut total_more_frequent = 1;
    for i in 0..most_frequent_nums.len() {
        total_more_frequent *= most_frequent_nums[i];
    }

    println!(
        "Multiplication of most frequent IDs: {}",
        total_more_frequent
    );
}

fn less_frequent(entries: &Vec<(&i32, &i32)>) {
    let mut to_asc = entries.clone();
    to_asc.sort_by(|a, b| a.1.cmp(b.1));

    let less_frequent_nums: Vec<i32> = to_asc.into_iter().take(3).map(|(&key, _)| key).collect();

    let mut total_less_frequent = 1;
    for i in 0..less_frequent_nums.len() {
        total_less_frequent *= less_frequent_nums[i];
    }

    println!(
        "Multiplication of less frequent IDs: {}",
        total_less_frequent
    );
}

fn main() {
    let buf = read_file();
    let data = parse_input(&buf);
    let freq_map = create_hash_map(&data);
    let entries = get_entries_tuple(&freq_map);

    most_frequent(&entries);
    less_frequent(&entries);
}
