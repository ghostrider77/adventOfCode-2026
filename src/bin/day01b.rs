use std::collections::HashMap;
use std::io;

fn read_numbers() -> Vec<i64> {
    io::stdin()
        .lines()
        .map(|x| x.unwrap().trim().parse::<i64>().unwrap())
        .collect()
}

fn calc_product_of_least_frequent_ids(xs: &[i64]) -> i64 {
    let mut counts = HashMap::new();
    for &x in xs {
        *counts.entry(x).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by(|(_, a), (_, b)| a.cmp(b));
    entries
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product()
}

fn main() {
    let xs = read_numbers();
    let result = calc_product_of_least_frequent_ids(&xs);
    println!("{}", result);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_product_of_the_3_least_frequent_ids() {
        let xs = vec!(57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76);
        assert_eq!(calc_product_of_least_frequent_ids(&xs), 193050);
    }
}
