mod unoptimized_solution;

use std::{fs::File, io::Read, path::Path};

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

fn parse_input(buf: &String) -> (usize, usize, Vec<u8>, Vec<(usize, usize)>) {
    let grid: Vec<u8> = buf
        .lines()
        .flat_map(|line| {
            line.trim()
                .chars()
                .map(|chr| if chr == '#' { 1 } else { 0 })
        })
        .collect();

    let width = buf.lines().next().map_or(0, |line| line.trim().len());
    let height = &grid.len() / width;

    let trees: Vec<(usize, usize)> = grid
        .iter()
        .enumerate()
        .filter_map(|(idx, &cell)| (cell == 1).then_some((idx / width, idx % width)))
        .collect();

    (width, height, grid, trees)
}

fn count_simple_squares(
    width: usize,
    height: usize,
    grid: &Vec<u8>,
    trees: &Vec<(usize, usize)>,
) -> usize {
    let mut total_squares = 0;

    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            if r2 != r1 {
                break;
            }

            let dist = c2 - c1;
            let btm_row = r1 + dist;

            if btm_row < height
                && grid[btm_row * width + c1] == 1
                && grid[btm_row * width + c2] == 1
            {
                total_squares += 1
            }
        }
    }

    total_squares
}

fn count_rotated_squares(
    width: usize,
    height: usize,
    grid: &Vec<u8>,
    trees: &Vec<(usize, usize)>,
) -> usize {
    let mut total_squares = 0;

    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r2, c2) in &trees[i + 1..] {
            if c2 <= c1 {
                continue;
            }

            let delta_row = r2 - r1;
            let delta_col = c2 - c1;

            let r3 = r1 + delta_col;
            let r4 = r2 + delta_col;

            if r4 < height && c1 >= delta_row {
                let c3 = c1 - delta_row;
                let c4 = c2 - delta_row;

                if grid[r3 * width + c3] == 1 && grid[r4 * width + c4] == 1 {
                    total_squares += 1
                }
            }
        }
    }

    total_squares
}

fn main() {
    let buf = read_file();
    let (width, height, grid, trees) = parse_input(&buf);

    // Part 1
    println!(
        "Total: {}",
        count_simple_squares(width, height, &grid, &trees)
    );

    // Part 2
    println!(
        "Total: {}",
        count_rotated_squares(width, height, &grid, &trees)
    );

    // For unoptimized, initial solution:
    // count_unoptimized();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple_squares(map: &str) -> usize {
        let (width, height, grid, trees) = parse_input(&map.to_string());
        count_simple_squares(width, height, &grid, &trees)
    }

    fn rotated_squares(map: &str) -> usize {
        let (width, height, grid, trees) = parse_input(&map.to_string());
        count_rotated_squares(width, height, &grid, &trees)
    }

    #[test]
    fn test_count_simple_squares() {
        let map = "#...#\n\
            .....\n\
            .....\n\
            .....\n\
            #...#";
        assert_eq!(simple_squares(map), 1);

        let map = "#...#..\n\
            .......\n\
            ..#...#\n\
            .......\n\
            #...#..\n\
            .......\n\
            ..#...#";
        assert_eq!(simple_squares(map), 2);

        let map = "#.#.#\n\
            .....\n\
            #.#.#\n\
            .....\n\
            #.#.#";
        assert_eq!(simple_squares(map), 5);

        let map = "#####\n\
            #####\n\
            #####\n\
            #####\n\
            #####";
        assert_eq!(simple_squares(map), 30);
    }

    #[test]
    fn test_count_rotated_squares() {
        let map = ".#.\n\
            #.#\n\
            .#.";
        assert_eq!(rotated_squares(map), 1);

        let map = "#.#.#\n\
            .....\n\
            #.#.#\n\
            .....\n\
            #.#.#";
        assert_eq!(rotated_squares(map), 6);

        let map = "#####\n\
            #####\n\
            #####\n\
            #####\n\
            #####";
        assert_eq!(rotated_squares(map), 50);
    }
}
