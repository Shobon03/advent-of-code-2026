use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    io::Read,
    path::Path,
};

const FILENAME: &str = "input";

#[derive(Debug)]
enum Rule<'a> {
    At((isize, isize)),
    From((isize, isize), &'a str),
    Between(&'a str, &'a str),
}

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
    buf.lines().map(str::trim).collect()
}

fn parse_coords(s: &str) -> (isize, isize) {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("could not parse coords: {}", s));

    let x = x
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("could not parse coord x '{}': {}", x, e));

    let y = y
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("could not parse coord y '{}': {}", y, e));

    (x, y)
}

fn calculate_midpoint((x1, y1): (isize, isize), (x2, y2): (isize, isize)) -> (isize, isize) {
    ((x1 + x2) / 2, (y1 + y2) / 2)
}

fn transform_point((x, y): (isize, isize), (tx, ty): (isize, isize)) -> (isize, isize) {
    (x + tx, y + ty)
}

fn resolve_coord<'a>(
    point: &'a str,
    coords: &HashMap<&'a str, Rule<'a>>,
    memo: &mut HashMap<&'a str, (isize, isize)>,
) -> (isize, isize) {
    if let Some(&new_point) = memo.get(point) {
        return new_point;
    }

    let Some(coord) = coords.get(point) else {
        panic!("point not found for: {}", point);
    };

    let new_point = match *coord {
        Rule::At(coord) => coord,
        Rule::From(coord, target) => {
            let transform = resolve_coord(target, coords, memo);
            transform_point(coord, transform)
        }
        Rule::Between(a, b) => {
            let p = resolve_coord(a, coords, memo);
            let q = resolve_coord(b, coords, memo);

            calculate_midpoint(p, q)
        }
    };

    memo.insert(point, new_point);
    new_point
}

fn find_point_coords(instructions: &Vec<&str>, point_to_find: &str) -> (isize, isize) {
    let mut coords: HashMap<&str, Rule> = HashMap::new();
    for inst in instructions {
        if let Some((p, coord)) = inst.split_once(" is at ") {
            coords.insert(p, Rule::At(parse_coords(coord)));
        } else if let Some((p, rest)) = inst.split_once(" is between ") {
            if let Some((q, r)) = rest.split_once(" and ") {
                coords.insert(p, Rule::Between(q, r));
            }
        } else if let Some((rest, p)) = inst.split_once(" from ") {
            if let Some((q, coord)) = rest.split_once(" is ") {
                coords.insert(q, Rule::From(parse_coords(coord), p));
            }
        }
    }

    let mut memo = HashMap::new();
    resolve_coord(point_to_find, &coords, &mut memo)
}

fn find_point_coords_multiple(instructions: &Vec<&str>, point_to_find: &str) -> (isize, isize) {
    let mut equations: Vec<(Vec<(&str, f64)>, f64, f64)> = Vec::new();
    let mut point_ids: HashMap<&str, usize> = HashMap::new();

    for inst in instructions {
        if let Some((p, coord)) = inst.split_once(" is at ") {
            let (x, y) = parse_coords(coord);
            equations.push((vec![(p, 1.0)], x as f64, y as f64));
        } else if let Some((p, rest)) = inst.split_once(" is between ") {
            if let Some((q, r)) = rest.split_once(" and ") {
                equations.push((vec![(p, 2.0), (q, -1.0), (r, -1.0)], 0.0, 0.0));
            }
        } else if let Some((rest, p)) = inst.split_once(" from ") {
            if let Some((q, coord)) = rest.split_once(" is ") {
                let (dx, dy) = parse_coords(coord);
                equations.push((vec![(q, 1.0), (p, -1.0)], dx as f64, dy as f64));
            }
        }
    }

    for (terms, _, _) in &equations {
        for &(point, _) in terms {
            if point != point_to_find && !point_ids.contains_key(point) {
                let next_id = point_ids.len();
                point_ids.insert(point, next_id);
            }
        }
    }

    let target_id = point_ids.len();

    const EPS: f64 = 1e-9;

    let mut pivots: HashMap<usize, (BTreeMap<usize, f64>, f64, f64)> = HashMap::new();
    for (terms, mut rx, mut ry) in equations {
        let mut row: BTreeMap<usize, f64> = BTreeMap::new();
        for (point, coef) in terms {
            let id = point_ids.get(point).copied().unwrap_or(target_id);
            let new_val = row.get(&id).copied().unwrap_or(0.0) + coef;
            if new_val.abs() < EPS {
                row.remove(&id);
            } else {
                row.insert(id, new_val);
            }
        }

        while let Some((col, factor)) = row.first_key_value().map(|(&c, &f)| (c, f)) {
            if let Some((pivot_row, prx, pry)) = pivots.get(&col) {
                for (&c, &val) in pivot_row {
                    let new_val = row.get(&c).copied().unwrap_or(0.0) - factor * val;
                    if new_val.abs() < EPS {
                        row.remove(&c);
                    } else {
                        row.insert(c, new_val);
                    }
                }

                rx -= factor * prx;
                ry -= factor * pry;
            } else {
                for val in row.values_mut() {
                    *val /= factor;
                }

                rx /= factor;
                ry /= factor;

                pivots.insert(col, (row, rx, ry));

                break;
            }
        }
    }

    let (_, rx, ry) = pivots
        .get(&target_id)
        .unwrap_or_else(|| panic!("could not resolve point: {}", point_to_find));

    (rx.round() as isize, ry.round() as isize)
}

fn main() {
    let buf = read_file();
    let data = parse_input(&buf);

    // Part 1
    println!(
        "Coords for the SHOVEL: {:?}",
        find_point_coords(&data, "SHOVEL")
    );

    // Part 2
    println!(
        "Coords for the X: {:?}",
        find_point_coords_multiple(&data, "X")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_point_coords() {
        let lines = "A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B";
        let data = parse_input(&lines);
        assert_eq!(find_point_coords(&data, "SHOVEL"), (10185, 13797));
    }

    #[test]
    fn test_find_point_coords_multiple() {
        let lines = "A is at 100,200
            C is at 50,180
    		F is at 150,280
    		A is +10,-20 from B
    		B is between C and D
            D is between E and F
            Y is +5,-5 from E
    		Y is between P and Q
            X is between Q and P";
        let data = parse_input(lines);
        assert_eq!(find_point_coords_multiple(&data, "X"), (115, 235));
    }
}
