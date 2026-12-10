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

    Some(Puzzle { seed, start: start + 100000000000000, length })
}

fn retrieve_password(Puzzle { seed, start, length }: &Puzzle) -> String {
    let n = seed.len();

    let trace_back_character = |mut k| {
        while k >= n {
            let d = k - n;
            let n = (((8 * d + 1) as usize).isqrt() + 1) / 2;
            let offset = d - n * (n - 1) / 2;
            k = 2 * n - 2 - offset;
        }

        seed.chars().nth(k).unwrap()
    };

    let mut password = String::new();
    for k in (start - 1)..(start + length - 1) {
        let next_char = trace_back_character(k);
        password.push(next_char);
    }

    password
}

fn main() {
    let lines = read_lines();
    let input = read_puzzle_input(&lines).unwrap();
    let result = retrieve_password(&input);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_password_is_generated_from_seed_for_large_start_index() {
        let lines = ["Seed: abcde", "Password start: 60", "Password length: 8"].map(|s| s.to_string());
        let input = read_puzzle_input(&lines).unwrap();
        assert_eq!(retrieve_password(&input), String::from("edebcaac"));
    }
}
