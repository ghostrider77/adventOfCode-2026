use std::cmp::Reverse;
use std::collections::{BinaryHeap, BTreeSet, HashMap, HashSet, VecDeque};
use std::io;

enum Direction {
    Up,
    Right,
    Down,
    Left,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Coord {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Region {
    nr_rows: i32,
    nr_cols: i32,
    walls: HashSet<Coord>,
    robots: BTreeSet<Coord>,
    shelters: BTreeSet<Coord>,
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
        let region = Region { nr_rows: nr_rows as i32, nr_cols: nr_cols as i32, walls, robots, shelters };
        regions.push(region);
    }

    regions
}

fn is_valid(coord @ Coord { x, y }: &Coord, Region { nr_rows, nr_cols, walls, .. }: &Region ) -> bool {
    0 <= *x && *x < *nr_rows && 0 <= *y && *y < *nr_cols && !walls.contains(coord)
}

fn find_shelter_distances(region @ Region { shelters, .. }: &Region) -> HashMap<Coord, i32> {
    let mut distances: HashMap<Coord, i32> = shelters.iter().map(|&coord| (coord, 0)).collect();
    let mut queue: VecDeque<Coord> = shelters.iter().copied().collect();

    while let Some(Coord { x, y }) = queue.pop_front() {
        let dist = distances[&Coord { x, y }];
        for (dx, dy) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
            let next_coord = Coord { x: x + dx, y: y + dy };
            if is_valid(&next_coord, region) && !distances.contains_key(&next_coord) {
                distances.insert(next_coord, dist + 1);
                queue.push_back(next_coord);
            }
        }
    }

    distances
}

fn get_valid_neighbors(region: &Region, positions: &BTreeSet<Coord>) -> Vec<BTreeSet<Coord>> {
    let next_position = |coord @ Coord { x, y }: Coord, direction: &Direction| {
        let next_coord = match direction {
            Direction::Up => Coord { x: x - 1, y },
            Direction::Right => Coord { x, y: y + 1 },
            Direction::Down => Coord { x: x + 1, y },
            Direction::Left => Coord { x, y: y - 1 },
        };
        if is_valid(&next_coord, region) {
            next_coord
        } else {
            coord
        }
    };

    [Direction::Up, Direction::Right, Direction::Down, Direction::Left]
        .iter()
        .map(|d| {
            positions
                .iter()
                .copied()
                .map(|p| next_position(p, d))
                .collect()
        })
        .filter(|p| p != positions)
        .collect()
}

fn find_shortest_distance(region @ Region { robots, shelters, .. }: &Region) -> i32 {
    let shelter_distances = find_shelter_distances(region);
    let heuristic = |positions: &BTreeSet<Coord>| {
        positions
            .iter()
            .map(|p| shelter_distances[p])
            .max()
            .unwrap_or(0)
    };

    let mut distances = HashMap::from([(robots.clone(), 0)]);
    let mut queue = BinaryHeap::new();
    queue.push(Reverse((heuristic(robots), Reverse(0), robots.clone())));

    while let Some(Reverse((_, Reverse(g), coords))) = queue.pop() {
        if g > distances[&coords] {
            continue;
        }

        if &coords == shelters {
            return g;
        }

        for neighbor in get_valid_neighbors(region, &coords) {
            let new_g = g + 1;
            if distances.get(&neighbor).is_none_or(|&d| new_g < d) {
                let f = new_g + heuristic(&neighbor);
                distances.insert(neighbor.clone(), new_g);
                queue.push(Reverse((f, Reverse(new_g), neighbor)));
            }
        }
    }

    panic!("No solution found");
}

fn product_of_minimal_instructions(regions: &[Region]) -> i64 {
    regions
        .iter()
        .map(|region| find_shortest_distance(region) as i64)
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
    fn test_minimum_number_of_steps_is_calculated_when_robots_move_in_unison() {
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
        assert_eq!(product_of_minimal_instructions(&regions), 11424);
    }
}
