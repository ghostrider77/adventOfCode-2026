use sscanf::sscanf;
use std::io;

#[derive(Debug)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug)]
enum Instruction {
    Add { x: i64, condition: Option<Condition> },
    Subtract { x: i64, condition: Option<Condition> },
}

impl Instruction {
    fn from_string(s: &str) -> Self {
        if let Some(x) = sscanf!(s, "acc = acc + {i64}") {
            Instruction::Add { x, condition: None }
        }
        else if let Some((x, op, y)) = sscanf!(s, "acc = acc + {i64} if acc {String} {i64}") {
            let condition = if op == "<" {
                Some(Condition::LessThan(y))
            } else {
                Some(Condition::GreaterThan(y))
            };
            Instruction::Add { x, condition }
        }
        else if let Some(x) = sscanf!(s, "acc = {i64} - acc") {
            Instruction::Subtract { x, condition: None }
        }
        else if let Some((x, op, y)) = sscanf!(s, "acc = {i64} - acc if acc {String} {i64}") {
            let condition = if op == "<" {
                Some(Condition::LessThan(y))
            } else {
                Some(Condition::GreaterThan(y))
            };
            Instruction::Subtract { x, condition }
        }
        else {
            panic!("Invalid instruction: {s}");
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

fn execute_instructions(instructions: &[Instruction], start_value: i64) -> i64 {
    let mut acc = start_value;
    for instruction in instructions {
        match instruction {
            Instruction::Add { x, condition } => {
                match condition {
                    None => acc += x,
                    Some(Condition::LessThan(y)) if acc < *y => acc += x,
                    Some(Condition::GreaterThan(y)) if acc > *y => acc += x,
                    _ => (),
                }
            }
            Instruction::Subtract { x, condition } => {
                match condition {
                    None => acc = x - acc,
                    Some(Condition::LessThan(y)) if acc < *y => acc = x - acc,
                    Some(Condition::GreaterThan(y)) if acc > *y => acc = x - acc,
                    _ => (),
                }
            }
        }
    }

    acc
}

fn main() {
    let lines = read_lines();
    let instructions = parse_instructions(&lines);
    let result = execute_instructions(&instructions, 2026);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_instructions_are_executed() {
        let lines = [
            "acc = acc + 48 if acc < 460",
            "acc = 1538 - acc",
            "acc = 2109 - acc if acc > 1055",
            "acc = acc + 513",
            "acc = acc + -8 if acc > 1554",
            "acc = 3937 - acc",
            "acc = 4773 - acc if acc > 2385",
            "acc = acc + 1 if acc > 2380",
            "acc = 4765 - acc if acc < 2382",
            "acc = acc + -1 if acc < 2384",
            "acc = 4769 - acc if acc < 2385",
            "acc = acc + -359",
            ].map(|s| s.to_string());
        let instructions = parse_instructions(&lines);
        assert_eq!(execute_instructions(&instructions, 2026), 3545);
    }
}
