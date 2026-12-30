use std::collections::HashSet;
use std::io;

use Direction::*;

#[derive(Debug)]
struct Coord {
    x: i64,
    y: i64,
}

#[derive(Debug)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug)]
struct Mainboard {
    nr_rows: i64,
    nr_cols: i64,
    traces: Vec<Vec<char>>,
}

fn read_lines() -> Vec<String> {
    io::stdin()
        .lines()
        .map(Result::unwrap)
        .collect()
}

fn parse_input(lines: &[String]) -> Mainboard {
    let line = lines.first().expect("Empty input.");
    let nr_rows = lines.len();
    let nr_cols = line.len();
    let traces = lines.iter().map(|row| row.chars().collect()).collect();
    Mainboard { nr_rows: nr_rows as i64, nr_cols: nr_cols as i64, traces }
}

fn get_printing_cost_of_a_trace(trace: char) -> i64 {
    match trace {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0
    }
}

fn get_possible_traces(direction: Direction, trace: char) -> HashSet<char> {
    match (direction, trace) {
        (North, '#') | (North, '-') | (North, 'L') | (North, 'J') => HashSet::from(['-', 'F', '7']),
        (North, '|') | (North, 'F') | (North, '7') => HashSet::from(['|', 'L', 'J']),
        (East, '#') | (East, '|') | (East, 'F') | (East, 'L') => HashSet::from(['|', 'J', '7']),
        (East, '-') | (East, '7') | (East, 'J') => HashSet::from(['-', 'F', 'L']),
        (South, '#') | (South, '-') | (South, 'F') | (South, '7') => HashSet::from(['-', 'L', 'J']),
        (South, '|') | (South, 'L') | (South, 'J') => HashSet::from(['|', 'F', '7']),
        (West, '#') | (West, '|') | (West, '7') | (West, 'J') => HashSet::from(['|', 'F', 'L']),
        (West, '-') | (West, 'F') | (West, 'L') => HashSet::from(['-', '7', 'J']),
        _ => HashSet::from(['|', '-', 'F', '7', 'L', 'J']),
    }
}

fn get_neighbors(Coord { x, y }: Coord, Mainboard { nr_rows, nr_cols, traces }: &Mainboard) -> [(Direction, char); 4] {
    let is_valid = |Coord { x: x0, y: y0 }| 0 <= x0 && x0 < *nr_rows && 0 <= y0 && y0 < *nr_cols;
    let coords = [
        (North, Coord { x: x - 1, y }),
        (East, Coord { x, y: y + 1 }),
        (South, Coord { x: x + 1, y }),
        (West, Coord { x, y: y - 1 }),
        ];

    coords.map(|(direction, coord @ Coord { x: x0, y: y0 })| {
        if is_valid(coord) {
            (direction, traces[x0 as usize][y0 as usize])
        } else {
            (direction, '#')
        }

    })
}

fn collect_allowed_traces(coord: Coord, board: &Mainboard) -> HashSet<char> {
    let neighbors = get_neighbors(coord, board);
    let mut allowed_traces = HashSet::from(['|', '-', 'F', '7', 'L', 'J']);
    for (direction, trace) in neighbors {
        let possible_traces = get_possible_traces(direction, trace);
        allowed_traces.retain(|t| possible_traces.contains(t));
    }

    allowed_traces
}

fn get_printing_cost(Mainboard { nr_rows, nr_cols, traces }: &Mainboard) -> i64 {
    let mut total_cost = 0;
    for x in 0..*nr_rows {
        for y in 0..*nr_cols {
            let trace = traces[x as usize][y as usize];
            let cost = get_printing_cost_of_a_trace(trace);
            let position_factor = x + 1 + 1000 * y;
            total_cost += cost * position_factor;
        }
    }

    total_cost
}

fn fill_missing_traces(board: &mut Mainboard) -> i64 {
    loop {
        let mut nr_changes = 0;
        for x in 0..board.nr_rows {
            for y in 0..board.nr_cols {
                if board.traces[x as usize][y as usize] == '.' {
                    let allowed_traces = collect_allowed_traces(Coord {x, y}, &board);
                    if allowed_traces.len() == 1 {
                        let trace = allowed_traces.iter().next().unwrap();
                        board.traces[x as usize][y as usize] = *trace;
                        nr_changes += 1;
                    }
                }
            }
        }

        if nr_changes == 0 {
            return get_printing_cost(board)
        }
    }
}

fn main() {
    let lines = read_lines();
    let mut board = parse_input(&lines);
    let result = fill_missing_traces(&mut board);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trace_printing_cost_is_calculated() {
        let test_cases: &[(&[&str], i64)] = &[
            (&["...#..", "......", "F...F.", "L..7..", "......", "...#.."], 290521),
            (&["F-7", "|#|", "L-J"], 50104),
            (&[
                "..........",
                ".|.F..|...",
                "..|....-..",
                "...L.F-..J",
                "L...#...-.",
                 ".....-...|",
                "..7#L..|..",
                "|.........",
                "..||..-.-.",
                "..........",
                ], 1853455),
        ];

        for (lines, expected) in test_cases {
            let input: Vec<String> = lines.iter().map(|&s| String::from(s)).collect();
            let mut board = parse_input(&input);
            assert_eq!(fill_missing_traces(&mut board), *expected);
        }
    }
}
