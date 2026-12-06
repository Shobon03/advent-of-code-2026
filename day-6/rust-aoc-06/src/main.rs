use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    panic,
    path::Path,
};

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
    buf.lines().map(|line| line.trim()).collect()
}

fn get_adjancency_list(lines: &Vec<&str>) -> HashMap<usize, Vec<usize>> {
    let mut adjacency_list: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in lines {
        if let Some((l, r)) = line.split_once('-') {
            let num: usize = match l.trim().parse() {
                Ok(num) => num,
                Err(error) => panic!("{}", error),
            };

            let nums: Vec<usize> = match r.split(',').map(|s| s.trim().parse::<usize>()).collect() {
                Ok(nums) => nums,
                Err(error) => panic!("{}", error),
            };

            for neighbor in nums {
                adjacency_list.entry(num).or_default().push(neighbor);
                adjacency_list.entry(neighbor).or_default().push(num);
            }
        }
    }

    adjacency_list
}

fn find_middle_id(adjacency_list: &HashMap<usize, Vec<usize>>) -> usize {
    let mut visited: HashSet<usize> = HashSet::from([0]);
    let mut frontier: HashSet<usize> = HashSet::from([0]);

    for (&node, conns) in adjacency_list {
        if conns.len() <= 3 {
            visited.insert(node);
            frontier.insert(node);
        }
    }

    while !frontier.is_empty() {
        let mut next_frontier = HashSet::new();

        for &num in &frontier {
            if let Some(conns) = adjacency_list.get(&num) {
                for &neighbor in conns {
                    if visited.insert(neighbor) {
                        next_frontier.insert(neighbor);
                    }
                }
            }
        }

        if next_frontier.is_empty() {
            return frontier.iter().next().copied().unwrap_or(0);
        }

        frontier = next_frontier;
    }

    unreachable!()
}

fn find_light_position(
    adjacency_list: &HashMap<usize, Vec<usize>>,
    id: usize,
    refs: [(isize, isize); 3],
) -> (isize, isize) {
    // Local coordinates
    let total_lights = adjacency_list.len().isqrt();
    let mut coords: HashMap<usize, (usize, usize)> = HashMap::with_capacity(adjacency_list.len());
    let mut grid = vec![vec![0; total_lights]; total_lights];

    for (&node, conns) in adjacency_list {
        if conns.len() == 2 {
            coords.insert(node, (0, 0));
            coords.insert(conns[0], (0, 1));
            coords.insert(conns[1], (1, 0));

            grid[0][0] = node;
            grid[1][0] = conns[0];
            grid[0][1] = conns[1];

            break;
        }
    }

    for x in 2..total_lights {
        let prev = grid[0][x - 1];
        let next = adjacency_list[&prev]
            .iter()
            .copied()
            .find(|nb| !coords.contains_key(nb) && adjacency_list[nb].len() <= 3)
            .unwrap();

        grid[0][x] = next;
        coords.insert(next, (x, 0));
    }

    for y in 1..total_lights {
        for x in 0..total_lights {
            if x == 0 && y == 1 {
                continue;
            }

            let above = grid[y - 1][x];
            let next = adjacency_list[&above]
                .iter()
                .copied()
                .find(|nb| !coords.contains_key(nb))
                .unwrap();

            grid[y][x] = next;
            coords.insert(next, (x, y));
        }
    }

    // Symmetry and rotation
    let [(x1, y1), (x2, y2), (x3, y3)] = refs;

    let transform = |i: usize, (x, y): (usize, usize)| -> (isize, isize) {
        let (x, y) = (x as isize, y as isize);
        match i {
            0 => (x, y),
            1 => (x, -y),
            2 => (-x, y),
            3 => (-x, -y),
            4 => (y, x),
            5 => (y, -x),
            6 => (-y, x),
            7 => (-y, -x),
            _ => unreachable!(),
        }
    };

    for i in 0..8 {
        let (tx1, ty1) = transform(i, coords[&1]);
        let (dx, dy) = (x1 - tx1, y1 - ty1);

        let (tx2, ty2) = transform(i, coords[&2]);
        let (tx3, ty3) = transform(i, coords[&3]);

        if (tx2 + dx, ty2 + dy) == (x2, y2) && (tx3 + dx, ty3 + dy) == (x3, y3) {
            let (tx, ty) = transform(i, coords[&id]);
            return (tx + dx, ty + dy);
        }
    }

    unreachable!()
}

fn main() {
    let buf = read_file();
    let data = parse_input(&buf);
    let adjacency_list = get_adjancency_list(&data);

    // Part 1
    println!("Middle ID: {}", find_middle_id(&adjacency_list));

    // Part 2
    println!(
        "Light 2026's coordinates: {:?}",
        find_light_position(&adjacency_list, 2026, [(47, 30), (29, 59), (56, 35)])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_input_data() -> HashMap<usize, Vec<usize>> {
        let input = "7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3";

        let data = parse_input(input);
        get_adjancency_list(&data)
    }

    #[test]
    fn test_find_middle_id() {
        assert_eq!(find_middle_id(&get_input_data()), 6);
    }

    #[test]
    fn test_get_light_position() {
        assert_eq!(
            find_light_position(&get_input_data(), 7, [(11, 20), (10, 22), (12, 20)]),
            (12, 22)
        );
    }
}
