use std::{collections::HashSet, fs::File, io::Read, path::Path};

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

fn parse_input(buf: &str) -> Vec<&str> {
    buf.lines().map(|line| line.trim()).collect()
}

fn count_line_operation(line: &str) -> usize {
    let mut total_op = 0;

    let line_len = line.len();
    let total_question_marks = line.chars().filter(|&chr| chr == '?').count();

    if total_question_marks == line_len {
        total_op += 1;
    } else {
        let mut unique_colors = line
            .chars()
            .filter(|&chr| chr != '?')
            .collect::<HashSet<_>>()
            .len()
            .max(1);

        let chars: Vec<char> = line.chars().collect();

        loop {
            let groups: Vec<Vec<char>> = chars.chunks(unique_colors).map(|c| c.to_vec()).collect();

            let width = unique_colors;
            let height = groups.len();

            let mut is_chunk_ideal = true;

            for col in 0..width {
                let mut curr_chr = groups[0][col];
                let mut has_more_than_one_letter_in_col = false;

                for row in 1..height {
                    let cmp_chr = groups[row].get(col).copied().unwrap_or('?');

                    if cmp_chr != '?' {
                        if curr_chr == '?' {
                            curr_chr = cmp_chr;
                        } else if curr_chr != cmp_chr {
                            has_more_than_one_letter_in_col = true;
                            break;
                        }
                    }
                }

                if has_more_than_one_letter_in_col {
                    is_chunk_ideal = false;
                    break;
                }
            }

            if is_chunk_ideal {
                break;
            }

            unique_colors += 1;
        }

        total_op += unique_colors;
    }

    total_op
}

fn count_barcode_operations(data: &Vec<&str>) -> usize {
    data.iter().map(|line| count_line_operation(line)).sum()
}

fn main() {
    let buf = read_file();
    let data = parse_input(&buf);

    // Part 1
    println!("Total: {}", count_barcode_operations(&data));

    // Part 2
    println!("Total: {}", count_line_operation(&data.concat()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_line_operation() {
        assert_eq!(count_line_operation(&"rgbrgbrgbr"), 3);
        assert_eq!(count_line_operation(&"?rv"), 2);
        assert_eq!(count_line_operation(&"o??v???y"), 5);
        assert_eq!(count_line_operation(&"??bg?v??"), 4);
        assert_eq!(count_line_operation(&"??b?????"), 1);
        assert_eq!(count_line_operation(&"???"), 1);
    }

    #[test]
    fn test_sample_total() {
        let sample = "rgbrgbrgbr\n\
            ?rv\n\
            o??v???y\n\
            ??bg?v??\n\
            ??b?????\n\
            ???";

        let lines = parse_input(&sample);
        let total: usize = lines.iter().map(|line| count_line_operation(line)).sum();

        assert_eq!(total, 16);
    }
}
