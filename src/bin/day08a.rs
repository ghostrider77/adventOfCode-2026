use sscanf::sscanf;
use std::io;

#[derive(Debug)]
struct Puzzle {
    seed: String,
    start: usize,
    length: usize,
}

fn read_lines() -> Vec<String> {
    io::stdin()
        .lines()
        .map(Result::unwrap)
        .collect()
}

fn read_puzzle_input(lines: &[String]) -> Option<Puzzle> {
    let [l1, l2, l3] = lines else {
        return None;
    };

    let seed = sscanf!(l1, "Seed: {String}")?;
    let start = sscanf!(l2, "Password start: {usize}")?;
    let length = sscanf!(l3, "Password length: {usize}")?;

    Some(Puzzle { seed, start, length })
}

fn generate_password(Puzzle { seed, start, length }: &Puzzle) -> String {
    let mut password = String::from(seed);
    let mut k = 1;
    while password.len() < start + length - 1 {
        let reversed_slice: String = password[(k-1)..(2*k-1)].chars().rev().collect();
        password.push_str(&reversed_slice);
        k += 1;
    }

    password[(start-1)..(start+length-1)].to_string()
}

fn main() {
    let lines = read_lines();
    let input = read_puzzle_input(&lines).unwrap();
    let result = generate_password(&input);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_password_is_generated_from_seed() {
        let lines = ["Seed: abcde", "Password start: 60", "Password length: 8"].map(|s| s.to_string());
        let input = read_puzzle_input(&lines).unwrap();
        assert_eq!(generate_password(&input), String::from("dceacbed"));
    }
}
