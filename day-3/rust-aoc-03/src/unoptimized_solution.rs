use std::{fs::File, io::Read, path::Path};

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

fn parse_input(buf: &String) -> Vec<String> {
    return match buf
        .lines()
        .map(|line| line.trim().parse::<String>())
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(data) => data,
        Err(error) => panic!("{}", error),
    };
}

fn count_simple_squares(data: &Vec<String>) {
    let mut p1 = 0;
    let mut curr_line_idx = 0;
    let mut total_squares = 0;
    while curr_line_idx < data.len() {
        if data[curr_line_idx].chars().nth(p1) == Some('#') {
            let mut p2 = p1 + 1;
            while p2 < data[curr_line_idx].len() {
                if data[curr_line_idx].chars().nth(p2) == Some('#') {
                    let dist = p2 - p1;
                    if dist + curr_line_idx < data.len() {
                        if data[dist + curr_line_idx].chars().nth(p1) == Some('#')
                            && data[dist + curr_line_idx].chars().nth(p2) == Some('#')
                        {
                            total_squares += 1;
                        }
                    }
                }

                p2 += 1;
            }
        }

        if p1 == data[curr_line_idx].len() {
            p1 = 0;
            curr_line_idx += 1;
        } else {
            p1 += 1;
        }
    }

    println!("Total squares: {}", total_squares);
}

fn count_rotated_squares(data: &Vec<String>) {
    let mut p1 = 0;
    let mut curr_line_idx = 0;
    let mut total_squares = 0;
    while curr_line_idx < data.len() {
        if data[curr_line_idx].chars().nth(p1) == Some('#') {
            let mut curr_line_idx_p2 = 0;
            while curr_line_idx_p2 < data.len() {
                let mut p2 = p1 + 1;
                while p2 < data[curr_line_idx_p2].len() {
                    if data[curr_line_idx_p2].chars().nth(p2) == Some('#') {
                        /*
                         * Square rotation:
                         *      Initial points:
                         *          A = (r1, c1)
                         *          B = (r2, c2)
                         *
                         *      Vector:
                         *          (Δr, Δc) = (r2 - r1, c2 - c1)
                         *
                         *      Rotating:
                         *          - (-Δc, Δr)
                         *          - (Δc, -Δr)
                         *
                         *      Next (valid) vertices:
                         *          C = (r1 - Δc, c1 + Δr)
                         *          D = (r2 - Δc, c2 + Δr)
                         */

                        let delta_col = p2 - p1;

                        if let (Some(delta_row), Some(p3_row), Some(p4_row)) = (
                            curr_line_idx_p2.checked_sub(curr_line_idx),
                            curr_line_idx.checked_sub(delta_col),
                            curr_line_idx_p2.checked_sub(delta_col),
                        ) {
                            let p3_col = p1 + delta_row;
                            let p4_col = p2 + delta_row;

                            if p3_row < data.len()
                                && p4_row < data.len()
                                && p3_col < data[p3_row].len()
                                && p4_col < data[p4_row].len()
                                && data[p3_row].chars().nth(p3_col) == Some('#')
                                && data[p4_row].chars().nth(p4_col) == Some('#')
                            {
                                total_squares += 1;
                            }
                        }
                    }

                    p2 += 1;
                }

                curr_line_idx_p2 += 1;
            }
        }

        if p1 == data[curr_line_idx].len() {
            p1 = 0;
            curr_line_idx += 1;
        } else {
            p1 += 1;
        }
    }

    println!("Total squares: {}", total_squares);
}

pub fn count_unoptimized() {
    println!("\nStarting unoptimized solution...");

    let buf = read_file();
    let data = parse_input(&buf);

    // Part 1
    count_simple_squares(&data);

    // Part 2
    count_rotated_squares(&data);
}
