use std::collections::{HashMap, HashSet, VecDeque};
use std::io;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct Coord {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Region {
    nr_rows: i32,
    nr_cols: i32,
    walls: HashSet<Coord>,
    robot_starts: HashSet<Coord>,
    shelters: HashSet<Coord>,
}

fn read_lines() -> Vec<String> {
    io::stdin()
        .lines()
        .map(Result::unwrap)
        .collect()
}

fn parse_input(lines: &[String]) -> Vec<Region> {
    let chunks: Vec<&[String]> = lines.split(|line| line.is_empty()).collect();

    let mut regions = Vec::new();
    for chunk in chunks {
        let line = chunk.first().unwrap();
        let nr_rows = chunk.len();
        let nr_cols = line.len();
        let mut coords = Vec::with_capacity(nr_cols * nr_rows);
        for (x, row) in chunk.iter().enumerate() {
            for (y, c) in row.chars().enumerate() {
                coords.push((Coord {x: x as i32, y: y as i32}, c));
            }
        }
        let walls = coords.iter().filter_map(|(coord, c)| (*c == '#').then_some(*coord)).collect();
        let robots = coords.iter().filter_map(|(coord, c)| (*c == '@').then_some(*coord)).collect();
        let shelters = coords.iter().filter_map(|(coord, c)| (*c == 'S').then_some(*coord)).collect();
        let region = Region { nr_rows: nr_rows as i32, nr_cols: nr_cols as i32, walls, robot_starts: robots, shelters };
        regions.push(region);
    }

    regions
}

fn get_valid_neighbors(Region { nr_rows, nr_cols, walls, .. }: &Region, Coord { x, y }: Coord) -> Vec<Coord> {
    let is_valid = |Coord { x: x0, y: y0 }: &Coord| {0 <= *x0 && *x0 < *nr_rows && 0 <= *y0 && *y0 < *nr_cols};
    let neighbors = [Coord { x, y: y + 1}, Coord {  x: x + 1, y }, Coord { x, y: y - 1}, Coord { x: x - 1, y}];
    neighbors
        .into_iter()
        .filter(|coord| is_valid(coord) && !walls.contains(coord))
        .collect()
}

fn find_shortest_distance(region @ Region { shelters, .. }: &Region, initial_robot: Coord) -> i32 {
    let mut distances: HashMap<Coord, i32> = HashMap::new();
    distances.insert(initial_robot, 0);

    let mut queue = VecDeque::new();
    queue.push_back(initial_robot);
    while let Some(coord) = queue.pop_front() {
        let neighbors = get_valid_neighbors(region, coord);
        for neighbor in neighbors {
            if !distances.contains_key(&neighbor) {
                queue.push_back(neighbor);
                distances.insert(neighbor, distances[&coord] + 1);
            }
        }
    }

    shelters
        .iter()
        .filter_map(|k| distances.get(k).copied())
        .min()
        .unwrap()
}

fn get_fewest_instructions(region @ Region { robot_starts, .. } : &Region) -> i32 {
    robot_starts
        .iter()
        .map(|&coord| find_shortest_distance(region, coord))
        .sum()
}

fn product_of_minimal_instructions(regions: &[Region]) -> i64 {
    regions
        .iter()
        .map(|region| get_fewest_instructions(region) as i64)
        .product()
}

fn main() {
    let lines = read_lines();
    let regions = parse_input(&lines);
    let result = product_of_minimal_instructions(&regions);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minimum_number_of_steps_is_calculated() {
        let lines = [
            "###################",
            "#@#...#@....#@....#",
            "#.#.#.#.###.#.#####",
            "#...#.#.#.#.#.#...#",
            "#.#####.#.#.#.#.#.#",
            "#....S#...#S#...#S#",
            "###################",
            "",
            "#########################",
            "#@..#.#@....#@..#.#@....#",
            "#.###.#.#####.#.#.#####.#",
            "#.....#.#...#.#.#.#.#...#",
            "#####.#.#.###.###.#.#.###",
            "#....S#....S#....S#....S#",
            "#########################",
            "",
            "#########################",
            "#@..#...#@....#.#@......#",
            "#.#.#.#.#.#####.#.#.#####",
            "#.#...#.#.#.....#.#.....#",
            "#.#######.#.###.#.#####.#",
            "#...#...#.#...#.#.#...#.#",
            "#.#.#.###.###.#.#.###.#.#",
            "#.#....S#.....#S#...#..S#",
            "#########################"
            ].map(|s| s.to_string());
        let regions = parse_input(&lines);
        assert_eq!(product_of_minimal_instructions(&regions), 48384);
    }
}
