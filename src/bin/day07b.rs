use nalgebra::{DMatrix, DVector};
use sscanf::sscanf;
use std::collections::HashSet;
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

    fn nodes(&self) -> Vec<&str> {
        match self {
            Self::At { node, .. } => vec![node],
            Self::From { node, other, .. } => vec![node, other],
            Self::Between { node, n1, n2 } => vec![node, n1, n2],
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

fn collect_all_nodes(instructions: &[Instruction]) -> Vec<&str> {
    let mut nodes = HashSet::new();
    for instruction in instructions {
        nodes.extend(instruction.nodes());
    }

    nodes.iter().copied().collect()
}

fn find_target_coordinates(instructions: &[Instruction], target: &str) -> (i32, i32) {
    let all_nodes = collect_all_nodes(instructions);
    let m = all_nodes.len();
    let mut rows = Vec::new();
    let mut b_x = Vec::new();
    let mut b_y = Vec::new();

    for instruction in instructions {
        let mut row = vec![0.0; m];
        match instruction {
            Instruction::At { node, x, y } => {
                let ix = all_nodes.iter().position(|&n| n == node).unwrap();
                row[ix] = 1.0;
                rows.push(row);
                b_x.push(*x as f64);
                b_y.push(*y as f64);
            },
            Instruction::From { node, other, dx, dy } => {
                let node_ix = all_nodes.iter().position(|&n| n == node).unwrap();
                let other_ix = all_nodes.iter().position(|&n| n == other).unwrap();
                row[node_ix] = 1.0;
                row[other_ix] = -1.0;
                rows.push(row);
                b_x.push(*dx as f64);
                b_y.push(*dy as f64);
            },
            Instruction::Between { node, n1, n2 } => {
                row[all_nodes.iter().position(|&n| n == node).unwrap()] = 2.0;
                row[all_nodes.iter().position(|&n| n == n1).unwrap()] = -1.0;
                row[all_nodes.iter().position(|&n| n == n2).unwrap()] = -1.0;
                rows.push(row);
                b_x.push(0.0);
                b_y.push(0.0);
            }
        }
    }

    let target_ix = all_nodes.iter().position(|&n| n == target).unwrap();
    let matrix = DMatrix::from_row_iterator(rows.len(), m, rows.iter().flatten().copied());
    let bx = DVector::from_vec(b_x);
    let by = DVector::from_vec(b_y);

    let at = matrix.transpose();
    let mut ata = &at * &matrix;

    // Tikhonov-regularization
    let lambda = 1e-8;
    for i in 0..ata.nrows() {
        ata[(i, i)] += lambda;
    }
    let cholesky = ata.cholesky().unwrap();

    let x = cholesky.solve(&(&at * &bx));
    let y = cholesky.solve(&(&at * &by));
    (x[target_ix].round() as i32, y[target_ix].round() as i32)
}

fn main() {
    let lines = read_lines();
    let instructions = parse_instructions(&lines);
    let (x, y) = find_target_coordinates(&instructions, "X");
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
        assert_eq!(find_target_coordinates(&instructions, "SHOVEL"), (10185, 13797));
    }
}
