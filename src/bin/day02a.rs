use std::io;

fn read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();

    line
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

fn main() {
    let program = read_line().trim().to_string();
    let result = follow_program(&program);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_the_program_follows_the_waypoints() {
        let program = String::from("obbvb");
        assert_eq!(follow_program(&program), 16);
    }
}
