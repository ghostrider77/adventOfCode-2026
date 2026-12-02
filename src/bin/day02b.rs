use itertools::Itertools;
use std::collections::HashMap;
use std::io;
use std::iter::repeat;

fn read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();

    line
}

fn calc_color_counts(program: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for chr in program.chars() {
        *counts.entry(chr).or_insert(0) += 1;
    }
    counts
}

fn rearrange_program(color_counts: &HashMap<char, usize>, permutation: &[char]) -> String {
    permutation
        .iter()
        .flat_map(|&c| repeat(c).take(color_counts.get(&c).copied().unwrap_or(0)))
        .collect()
}

fn follow_program(program: &str) -> usize {
    let waypoints: String = String::from("roygbv");
    let n = waypoints.len();
    let double_waypoints = format!("{}{}", waypoints, waypoints);

    let mut steps = 0;
    let mut ix = 0;
    for chr in program.chars() {
        let d = double_waypoints[ix+1..].find(chr).unwrap() + 1;
        steps += d;
        ix = (ix + d) % n;
    }

    steps
}

fn calc_most_number_of_steps(program: &str) -> usize {
    let colors: Vec<char> = String::from("roygbv").chars().collect();
    let counts = calc_color_counts(program);

    let mut max_steps = 0;
    for perm in colors.iter().copied().permutations(colors.len()) {
        let modified_program = rearrange_program(&counts, &perm);
        let steps = follow_program(&modified_program);
        if steps > max_steps {
            max_steps = steps;
        }
    }

    max_steps
}

fn main() {
    let program = read_line().trim().to_string();
    let result = calc_most_number_of_steps(&program);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_the_most_number_of_steps_is_found_by_rearranging_the_colors() {
        let test_cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103)
        ];

        for (program, expected) in test_cases {
            assert_eq!(calc_most_number_of_steps(&String::from(program)), expected, "Failed for program: {program}");
        }
    }
}
