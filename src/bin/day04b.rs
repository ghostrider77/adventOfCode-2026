use std::io;

fn does_prefix_cover_barcode(barcode: &str, k: usize) -> bool {
    (0..k).all(|offset| {
        let mut group = barcode
            .chars()
            .skip(offset)
            .step_by(k)
            .filter(|&c| c != '?');

        group
            .next()
            .is_none_or(|first| group.all(|c| c == first))
    })
}

fn calc_shortest_instruction(barcode: &str) -> usize {
    let n = barcode.len();
    for k in 1..n {
        if does_prefix_cover_barcode(barcode, k) {
            return k;
        }
    }
    n
}

fn main() {
    let lines: Vec<String> = io::stdin().lines().map(Result::unwrap).collect();
    let barcode = lines.join("");
    let result = calc_shortest_instruction(&barcode);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_the_total_number_of_required_instructions_is_calculated_for_a_long_barcode() {
        let lines = [
            "rro??",
            "?g",
            "?g???",
            "??r?????",
            "??g?",
            "??",
            "yy?v?o",
            "???v",
            "b?g??",
            "?y??v?or",
            "????r?o",
            "??",
            "?????",
            "?r??v?r",
        ].map(String::from);
        assert_eq!(calc_shortest_instruction(&lines.join("")), 16)
    }
}
