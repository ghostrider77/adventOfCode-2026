use sscanf::sscanf;
use std::collections::HashMap;
use std::io;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Instruction {
    At { node: String, x: i32, y: i32 },
    From { node: String, other: String, dx: i32, dy: i32 },
    Between { node: String, n1: String, n2: String },
}

impl Instruction {
    fn from_string(s: &str) -> Self {
        if let Some((node, x, y)) = sscanf!(s, "{String} is at {i32},{i32}") {
            Instruction::At { node, x, y }
        } else if let Some((node, dx, dy, other)) =
            sscanf!(s, "{String} is {i32},{i32} from {String}")
        {
            Instruction::From { node, other, dx, dy }
        } else if let Some((node, n1, n2)) = sscanf!(s, "{String} is between {String} and {String}")
        {
            Instruction::Between { node, n1, n2 }
        } else {
            panic!("Invalid instruction: {s}");
        }
    }

    fn node(&self) -> &str {
        match self {
            Self::At { node, .. } | Self::From { node, .. } | Self::Between { node, .. } => node,
        }
    }
}

fn read_lines() -> Vec<String> {
    io::stdin()
        .lines()
        .map(Result::unwrap)
        .collect()
}

fn parse_instructions(lines: &[String]) -> Vec<Instruction> {
    lines
        .iter()
        .map(|line| Instruction::from_string(line))
        .collect()
}

fn create_node_to_instruction_mapping(instructions: &[Instruction]) -> HashMap<String, Vec<Instruction>> {
    let mut node_to_instructions = HashMap::new();
    for instruction in instructions {
        let node = instruction.node().to_owned();
        node_to_instructions
            .entry(node)
            .or_insert_with(Vec::new)
            .push(instruction.clone());
    }

    node_to_instructions
}

fn find_shovel_coordinates(instructions: &[Instruction]) -> (i32, i32) {
    let node_to_instructions = create_node_to_instruction_mapping(instructions);

    fn find(node: String, mapping: &HashMap<String, Vec<Instruction>>) -> (i32, i32) {
        let associated_instructions = mapping.get(&node).unwrap();
        if let Some(coord) =
            associated_instructions
                .iter()
                .find_map(|instruction| match instruction {
                    Instruction::At { x, y, .. } => Some((*x, *y)),
                    _ => None,
                })
        {
            return coord;

        } else {
            let coord = match associated_instructions.first().unwrap() {
                Instruction::At { x, y, .. } => (*x, *y),
                Instruction::From { other, dx, dy, .. } => {
                    let (x0, y0) = find(other.clone(), mapping);
                    (x0 + dx, y0 + dy)
                },
                Instruction::Between { n1, n2, .. } => {
                    let (x1, y1) = find(n1.clone(), mapping);
                    let (x2, y2) = find(n2.clone(), mapping);
                    ((x1 + x2) / 2, (y1 + y2) / 2)
                },
            };
            return coord
        };
    }

    find(String::from("SHOVEL"), &node_to_instructions)
}

fn main() {
    let lines = read_lines();
    let instructions = parse_instructions(&lines);
    let (x, y) = find_shovel_coordinates(&instructions);
    println!("{x},{y}");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_shovel_coordinates_are_found() {
        let lines = [
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
            ].map(|s| s.to_string());
        let instructions = parse_instructions(&lines);
        assert_eq!(find_shovel_coordinates(&instructions), (10185, 13797));
    }
}
