use std::collections::HashSet;
use std::io;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct Cell {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Grid {
    nr_rows: i32,
    nr_cols: i32,
    trees: HashSet<Cell>,
}

fn parse_input(lines: &[String]) -> Grid {
    let line = lines.first().expect("Empty input.");
    let nr_rows = lines.len();
    let nr_cols = line.len();
    let mut trees = HashSet::new();
    for (x, row) in lines.iter().enumerate() {
        for (y, chr) in row.chars().enumerate() {
            if chr == '#' {
                trees.insert(Cell {x: x as i32, y: y as i32});
            }
        }
    }

    Grid { nr_rows: nr_rows as i32, nr_cols: nr_cols as i32, trees }
}

fn squares_with_cell_as_top_left_corner(Cell {x, y}: Cell, Grid {nr_rows, nr_cols, trees}: &Grid) -> usize {
    let limit = *nr_rows.min(nr_cols);
    let mut count = 0;
    for k in 1..limit {
        for r in 0..k {
            let corners = [
                Cell {x, y},
                Cell {x: x + r, y: y + k - r},
                Cell {x: x + k, y: y + k - 2*r},
                Cell {x: x + k - r, y: y - r},
                ];
            if corners.iter().all(|corner| trees.contains(corner)) {
                count += 1;
            }
        }
    }

    count
}

fn count_squares(grid @ Grid { trees, .. }: &Grid) -> usize {
    trees
        .iter()
        .copied()
        .map(|cell| squares_with_cell_as_top_left_corner(cell, grid))
        .sum()
}

fn main() {
    let lines: Vec<String> = io::stdin().lines().map(Result::unwrap).collect();
    let grid = parse_input(&lines);
    let result = count_squares(&grid);
    println!("{}", result)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_number_of_potentially_rotated_squares_is_calculated() {
        let test_cases: &[(&[&str], usize)] = &[
            (&["#...#", ".....", ".....", ".....", "#...#"], 1),
            (&[".#...", "....#", ".....", "#....", "...#."], 1),
            (&["..#..", ".....", "#...#", ".....", "..#.."], 1),
            (&["....#..", ".......", "#......", ".......", "......#", ".......", "..#...."], 1),
            (&["#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#"], 6),
            (&["..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#.."], 6),
            (&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 5),
            (&["#######", "#######", "#######", "#######", "#######", "#######", "#######"], 196),
        ];

        for (lines, expected) in test_cases {
            let input: Vec<String> = lines.iter().map(|&s| String::from(s)).collect();
            let grid = parse_input(&input);
            assert_eq!(count_squares(&grid), *expected, "Failed for input:\n{}", lines.join("\n"));
        }
    }
}
