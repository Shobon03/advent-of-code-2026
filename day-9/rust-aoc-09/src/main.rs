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

fn parse_input(buf: &str) -> (Vec<char>, usize, usize, usize) {
    let lines: Vec<char> = buf.lines().flat_map(|line| line.trim().chars()).collect();

    let width = buf
        .lines()
        .next()
        .unwrap_or_else(|| panic!("could not parse input line"))
        .trim()
        .len();
    let height = lines.len() / width;
    let total_free = lines.iter().filter(|&&c| c != '#').count();

    (lines, width, height, total_free)
}

fn _print_mainboard(mainboard: &[char], width: usize) {
    for row in mainboard.chunks(width) {
        for &c in row {
            print!("{} ", c);
        }

        println!();
    }
}

fn find_piece(l: bool, t: bool, r: bool, b: bool) -> Option<char> {
    match (l, t, r, b) {
        (true, true, false, false) => Some('J'),
        (true, false, true, false) => Some('-'),
        (true, false, false, true) => Some('7'),
        (false, true, true, false) => Some('L'),
        (false, true, false, true) => Some('|'),
        (false, false, true, true) => Some('F'),
        _ => None,
    }
}

fn get_neighboring_pieces(
    mainboard: &[char],
    width: usize,
    height: usize,
    row: usize,
    col: usize,
    idx: usize,
) -> ((bool, bool, bool, bool), (bool, bool, bool, bool)) {
    let (l, t, r, b) = (
        if col > 0 { mainboard[idx - 1] } else { '#' },
        if row > 0 { mainboard[idx - width] } else { '#' },
        if col + 1 < width {
            mainboard[idx + 1]
        } else {
            '#'
        },
        if row + 1 < height {
            mainboard[idx + width]
        } else {
            '#'
        },
    );

    let (mc_l, mc_t, mc_r, mc_b) = (
        matches!(l, '-' | 'F' | 'L'),
        matches!(t, '|' | 'F' | '7'),
        matches!(r, '-' | '7' | 'J'),
        matches!(b, '|' | 'L' | 'J'),
    );

    let (p_l, p_t, p_r, p_b) = (
        !mc_l && l != '.',
        !mc_t && t != '.',
        !mc_r && r != '.',
        !mc_b && b != '.',
    );

    ((mc_l, mc_t, mc_r, mc_b), (p_l, p_t, p_r, p_b))
}

fn repair_mainboard(mainboard: &mut [char], width: usize, height: usize) -> bool {
    loop {
        let mut has_changed = false;

        for i in 0..mainboard.len() {
            if mainboard[i] == '.' {
                let (row, col) = (i / width, i % width);

                let ((mc_l, mc_t, mc_r, mc_b), (p_l, p_t, p_r, p_b)) =
                    get_neighboring_pieces(mainboard, width, height, row, col, i);

                let (total_mc, total_p) = (
                    [mc_l, mc_t, mc_r, mc_b].into_iter().filter(|&x| x).count(),
                    [p_l, p_t, p_r, p_b].into_iter().filter(|&x| x).count(),
                );

                if total_mc > 2 {
                    return false;
                }

                if total_p > 2 {
                    return false;
                }

                let piece: Option<char> = find_piece(mc_l, mc_t, mc_r, mc_b)
                    .or_else(|| find_piece(!p_l, !p_t, !p_r, !p_b));

                if let Some(piece) = piece {
                    mainboard[i] = piece;
                    has_changed = true;
                }
            }
        }

        if !has_changed {
            break;
        }
    }

    true
}

fn has_valid_loops(mainboard: &[char], width: usize, total_free: usize) -> bool {
    let mut visited: Vec<bool> = vec![false; mainboard.len()];

    for i in 0..mainboard.len() {
        if visited[i] || matches!(mainboard[i], '.' | '#') {
            continue;
        }

        visited[i] = true;

        let mut count = 0;
        let mut is_closed = true;

        let mut search: Vec<usize> = Vec::from([i]);
        while let Some(curr) = search.pop() {
            count += 1;

            let (n1, n2) = match mainboard[curr] {
                '|' => (curr - width, curr + width),
                '-' => (curr - 1, curr + 1),
                'F' => (curr + 1, curr + width),
                '7' => (curr - 1, curr + width),
                'L' => (curr - width, curr + 1),
                'J' => (curr - width, curr - 1),
                _ => continue,
            };

            for j in [n1, n2] {
                if mainboard[j] == '.' {
                    is_closed = false;
                } else if !visited[j] {
                    visited[j] = true;
                    search.push(j);
                }
            }
        }

        if is_closed && count < total_free {
            return false;
        }
    }

    true
}

fn search_loops_and_repair(
    mainboard: &mut [char],
    width: usize,
    height: usize,
    total_free: usize,
) -> Option<Vec<char>> {
    if !repair_mainboard(mainboard, width, height) {
        return None;
    }

    if !has_valid_loops(mainboard, width, total_free) {
        return None;
    }

    let all_pieces = [
        ('J', true, true, false, false),
        ('-', true, false, true, false),
        ('7', true, false, false, true),
        ('L', false, true, true, false),
        ('|', false, true, false, true),
        ('F', false, false, true, true),
    ];

    let mut best_idx: Option<usize> = None;
    let mut best_candidates: Vec<char> = Vec::new();

    for i in 0..mainboard.len() {
        if mainboard[i] == '.' {
            let (row, col) = (i / width, i % width);

            let ((mc_l, mc_t, mc_r, mc_b), (p_l, p_t, p_r, p_b)) =
                get_neighboring_pieces(mainboard, width, height, row, col, i);

            let candidates: Vec<char> = all_pieces
                .iter()
                .filter(|&&(_, l, t, r, b)| {
                    (!mc_l || l)
                        && (!mc_t || t)
                        && (!mc_r || r)
                        && (!mc_b || b)
                        && !(p_l && l)
                        && !(p_t && t)
                        && !(p_r && r)
                        && !(p_b && b)
                })
                .map(|&(ch, ..)| ch)
                .collect();

            if best_idx.is_none() || candidates.len() < best_candidates.len() {
                best_idx = Some(i);
                best_candidates = candidates;

                if best_candidates.len() == 2 {
                    break;
                }
            }
        }
    }

    let Some(idx) = best_idx else {
        return Some(mainboard.to_vec());
    };

    for piece in best_candidates {
        let mut next = mainboard.to_vec();
        next[idx] = piece;

        if let Some(solution) = search_loops_and_repair(&mut next, width, height, total_free) {
            return Some(solution);
        }
    }

    None
}

fn calculate_total_print_time(mainboard: &[char], width: usize) -> usize {
    let get_char_time = |c: char| -> usize {
        match c {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        }
    };

    let mut total_time = 0;
    for i in 0..mainboard.len() {
        let (row, col) = (i / width, i % width);
        let base_time = get_char_time(mainboard[i]);

        total_time += base_time * (1 + row + col * 1000);
    }

    total_time
}

fn main() {
    let buf = read_file();
    let (mut mainboard, width, height, total_free) = parse_input(&buf);

    repair_mainboard(&mut mainboard, width, height);

    // Part 1
    println!(
        "Print time: {} microseconds",
        calculate_total_print_time(&mainboard, width)
    );

    // Part 2
    let fully_repaired_mainboard =
        match search_loops_and_repair(&mut mainboard, width, height, total_free) {
            Some(mb) => mb,
            None => vec![],
        };
    println!(
        "Print time (fully repaired): {} microseconds",
        calculate_total_print_time(&fully_repaired_mainboard, width)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_mainboards() -> (&'static str, &'static str, &'static str) {
        let mainboard = "...#..
            ......
            F...F.
            L..7..
            ......
            ...#..";

        let repaired_mainboard = "F-7#F7
            L.....
            F..JF.
            L..7..
            F.....
            L-J#LJ";

        let fully_repaired_mainboard = "F-7#F7
            L7|FJ|
            FJLJFJ
            L7F7L7
            FJ|L7|
            L-J#LJ";

        (mainboard, repaired_mainboard, fully_repaired_mainboard)
    }

    #[test]
    fn test_repair_mainboard() {
        let (mainboard_str, corect_mainboard_str, _) = get_mainboards();

        let (mut mainboard, width, height, _) = parse_input(&mainboard_str);
        let (correct, _, _, _) = parse_input(&corect_mainboard_str);

        repair_mainboard(&mut mainboard, width, height);
        assert_eq!(mainboard, correct);
    }

    #[test]
    fn test_get_print_time() {
        let (mainboard_str, _, _) = get_mainboards();

        let (mut mainboard, width, height, _) = parse_input(&mainboard_str);
        repair_mainboard(&mut mainboard, width, height);

        let total_time = calculate_total_print_time(&mainboard, width);
        assert_eq!(total_time, 290521);
    }

    #[test]
    fn test_repair_mainboard_to_its_fullest() {
        let (mainboard_str, _, fully_repaired_mainboard_str) = get_mainboards();

        let (mut mainboard, width, height, total_free) = parse_input(&mainboard_str);
        let (correct, _, _, _) = parse_input(&fully_repaired_mainboard_str);

        let fully_repaired_mainboard =
            search_loops_and_repair(&mut mainboard, width, height, total_free);

        assert_eq!(Some(correct), fully_repaired_mainboard);
    }
}
