use std::collections::{HashMap, HashSet, VecDeque};
use std::io;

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

fn find_nodes_with_given_distance(graph: &Graph, start_node: i32, dist: i32) -> HashSet<i32> {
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
        .into_iter()
        .filter_map(|(node, d)| (d == dist).then_some(node))
        .collect()
}

fn find_center_of_lights_grid(graph: &Graph) -> i32 {
    let corners = find_corners(graph);
    let center_distance = graph.nr_nodes.isqrt() - 1;

    corners
        .iter()
        .map(|&c| find_nodes_with_given_distance(graph, c, center_distance))
        .reduce(|mut a, b| {a.retain(|node| b.contains(node)); a})
        .unwrap_or_default()
        .into_iter()
        .next()
        .unwrap()
}

fn main() {
    let lines = read_lines();
    let edges = parse_edges(&lines);
    let graph = Graph::from_edge_list(&edges);
    let result = find_center_of_lights_grid(&graph);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_the_center_of_the_grid_is_found() {
        let lines = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"].map(|s| s.to_string());
        let edges = parse_edges(&lines);
        let graph = Graph::from_edge_list(&edges);
        assert_eq!(find_center_of_lights_grid(&graph), 6);
    }
}
