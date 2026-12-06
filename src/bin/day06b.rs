use std::collections::{HashMap, VecDeque};
use std::io;

#[derive(Debug)]
struct Anchor {
    id: i32,
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Graph {
    nr_nodes: i32,
    adjacency_list: HashMap<i32, Vec<i32>>
}

impl Graph {
    fn from_edge_list(edges: &[(i32, i32)]) -> Self {
        let mut adjacency_list = HashMap::new();
        for &(start, end) in edges {
            adjacency_list.entry(start).or_insert_with(Vec::new).push(end);
            adjacency_list.entry(end).or_insert_with(Vec::new).push(start);
        }

        let nr_nodes = adjacency_list.keys().len() as i32;
        Graph { nr_nodes, adjacency_list }
    }
}

fn read_lines() -> Vec<String> {
    io::stdin()
        .lines()
        .map(Result::unwrap)
        .collect()
}

fn parse_edges(lines: &[String]) -> Vec<(i32, i32)> {
    fn parse(line: &str) -> Vec<(i32, i32)> {
        let (a, rest) = line.split_once('-').unwrap();
        let node: i32 = a.parse().unwrap();
        rest
            .split(',')
            .map(|neighbor| (node, neighbor.parse::<i32>().unwrap()))
            .collect()
    }

    lines
        .iter()
        .flat_map(|line| parse(line))
        .collect()
}

fn find_corners(graph: &Graph) -> Vec<i32> {
    graph
        .adjacency_list
        .iter()
        .filter_map(|(node, neighbors)| (neighbors.len() == 2).then_some(*node))
        .collect()
}

fn find_shortest_distance(graph: &Graph, start_node: i32, target_node: i32) -> i32 {
    let mut distances: HashMap<i32, i32> = HashMap::with_capacity(graph.nr_nodes as usize);
    distances.insert(start_node, 0);

    let mut queue = VecDeque::new();
    queue.push_back(start_node);
    while let Some(node) = queue.pop_front() {
        if let Some(neighbors) = graph.adjacency_list.get(&node) {
            for neighbor in neighbors {
                if !distances.contains_key(neighbor) {
                    queue.push_back(*neighbor);
                    distances.insert(*neighbor, distances[&node] + 1);
                }
            }
        }
    }

    distances
        .get(&target_node)
        .unwrap()
        .clone()
}

fn det((ux, uy): (i32, i32), (vx, vy): (i32, i32)) -> i32 {
    ux * vy - uy * vx
}

fn find_coordinate_of_node(graph: &Graph, [a1, a2, a3]: &[Anchor; 3], target_node: i32) -> (i32, i32) {
    let Anchor { id: id1, x: x1, y: y1 } = *a1;
    let Anchor { id: id2, x: x2, y: y2 } = *a2;
    let Anchor { id: id3, x: x3, y: y3 } = *a3;
    let side_length = graph.nr_nodes.isqrt() - 1;

    let corners = find_corners(graph);
    let corner1 = *corners.iter().next().unwrap();
    let corner2 = corners
        .iter()
        .copied()
        .find(|&c| find_shortest_distance(graph, corner1, c) == side_length)
        .unwrap();

    let d1 = find_shortest_distance(graph, corner1, target_node);
    let d2 = find_shortest_distance(graph, corner2, target_node);

    let relative_coordinates = |node| {
        (find_shortest_distance(graph, corner1, node) - d1, find_shortest_distance(graph, corner2, node) - d2)
    };

    let s1 = relative_coordinates(id1);
    let s2 = relative_coordinates(id2);
    let s3 = relative_coordinates(id3);

    let w1 = det(s2, s3);
    let w2 = det(s3, s1);
    let w3 = det(s1, s2);
    let w = w1 + w2 + w3;

     ((w1 * x1 + w2 * x2 + w3 * x3) / w, (w1 * y1 + w2 * y2 + w3 * y3) / w)
}

fn main() {
    let lines = read_lines();
    let edges = parse_edges(&lines);
    let graph = Graph::from_edge_list(&edges);
    let anchors = [Anchor { id: 1, x: 47, y: 30 }, Anchor { id: 2, x: 29, y: 59 }, Anchor { id: 3, x: 56, y: 35 }];
    let (x, y) = find_coordinate_of_node(&graph, &anchors, 2026);
    println!("{x},{y}");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_coordinate_of_a_node_is_found_based_on_the_coordinates_of_anchor_points() {
        let lines = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"].map(|s| s.to_string());
        let edges = parse_edges(&lines);
        let graph = Graph::from_edge_list(&edges);
        let anchors = [Anchor { id: 1, x: 11, y: 20 }, Anchor { id: 2, x: 10, y: 22 }, Anchor { id: 3, x: 12, y: 20 }];
        assert_eq!(find_coordinate_of_node(&graph, &anchors, 7), (12, 22));
    }
}
