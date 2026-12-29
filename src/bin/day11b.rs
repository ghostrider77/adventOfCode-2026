use sscanf::sscanf;
use std::io;

#[derive(Debug, Clone)]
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

#[derive(Clone, Debug)]
struct Interval {
    a: i64,
    b: i64,
}

impl Interval {
    fn filter(&self, condition: Condition) -> Option<Self> {
        match condition {
            Condition::GreaterThan(k) => {
                let c = self.a.max(k + 1);
                if c > self.b {
                    None
                } else {
                    Some(Interval { a: c, b: self.b })
                }
            }
            Condition::LessThan(k) => {
                let c = self.b.min(k - 1);
                if c < self.a {
                    None
                } else {
                    Some(Interval { a: self.a, b: c })
                }
            }
        }
    }

    fn len(&self) -> i64 {
        self.b - self.a + 1
    }

    fn new(a: i64, b: i64) -> Self {
        Interval { a: a.min(b), b: a.max(b) }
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

fn apply_inverse(instruction: &Instruction, interval @ Interval { a, b }: Interval) -> Vec<Option<Interval>> {
    match instruction {
        Instruction::Add { x, condition: None } => vec![Some(Interval::new(a - x, b - x))],
        Instruction::Add { x, condition: Some(cond @ Condition::LessThan(k)) } => {
            let i1 = Interval::new(a - x, b - x).filter(cond.clone());
            let i2 = interval.filter(Condition::GreaterThan(k - 1));
            vec![i1, i2]
        },
        Instruction::Add { x, condition: Some(cond @ Condition::GreaterThan(k)) } => {
            let i1 = Interval::new(a - x, b - x).filter(cond.clone());
            let i2 = interval.filter(Condition::LessThan(k + 1));
            vec![i1, i2]
        },
        Instruction::Subtract { x, condition: None } => vec![Some(Interval::new(x - b, x - a))],
        Instruction::Subtract { x, condition: Some(cond @ Condition::LessThan(k)) } => {
            let i1 = Interval::new(x - a, x - b).filter(cond.clone());
            let i2 = interval.filter(Condition::GreaterThan(k - 1));
            vec![i1, i2]
        },
        Instruction::Subtract { x, condition: Some(cond @ Condition::GreaterThan(k)) } => {
            let i1 = Interval::new(x - a, x - b).filter(cond.clone());
            let i2 = interval.filter(Condition::LessThan(k + 1));
            vec![i1, i2]
        },
    }
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    if intervals.len() == 0 {
        return vec![]
    }

    intervals.sort_by(|Interval { a: a1, .. }, Interval { a: a2, .. }| a1.cmp(a2));
    let mut merged = Vec::new();
    let mut current_interval = intervals[0].clone();
    for next_iterval in intervals.iter().skip(1) {
        if current_interval.b + 1 >= next_iterval.a {
            current_interval = Interval::new(current_interval.a, next_iterval.b.max(current_interval.b));
        } else {
            merged.push(current_interval);
            current_interval = next_iterval.clone();
        }
    }

    merged.push(current_interval);
    merged
}

fn execute_inverse_instructions(instructions: &[Instruction], start_value: i64) -> i64 {
    let mut intervals = vec![Interval::new(start_value, start_value)];
    for instruction in instructions.iter().rev() {
        intervals =
            intervals
                .iter()
                .cloned()
                .flat_map(|s| apply_inverse(instruction, s))
                .flatten()
                .collect();
        intervals = merge_intervals(intervals);
    }

    intervals
        .iter()
        .map(|s| s.len())
        .sum()
}

fn main() {
    let lines = read_lines();
    let instructions = parse_instructions(&lines);
    let result = execute_inverse_instructions(&instructions, 2026);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_inverse_instructions_are_executed() {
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
        assert_eq!(execute_inverse_instructions(&instructions, 2026), 40);
    }
}
