use itertools::Itertools;
use sscanf::sscanf;
use std::collections::HashSet;
use std::io;

#[derive(Debug)]
enum Button {
    Append {n: usize},
    Mul {n: usize},
    Div {n: usize},
    Replace {n: usize, m: usize},
    Oct,
    Bksp,
}

impl Button {
    fn from_string(s: &str) -> Self {
        if let Some(n) = sscanf!(s, "[{usize}]") {
            Button::Append { n }
        } else if let Some(n) = sscanf!(s, "[*{usize}]") {
            Button::Mul { n }
        } else if let Some(n) = sscanf!(s, "[/{usize}]") {
            Button::Div { n }
        } else if let Some((n, m)) = sscanf!(s, "[{usize}->{usize}]") {
            Button::Replace { n, m }
        } else if s == "[oct]" {
            Button::Oct
        } else if s == "[bksp]" {
            Button::Bksp
        } else {
            panic!("Invalid button: {s}");
        }
    }

    fn apply(&self, value: usize) -> usize {
        match self {
            Button::Append { n } => 10 * value + n,
            Button::Mul { n } => value * n,
            Button::Div { n } => value / n,
            Button::Replace { n, m } => value
                .to_string()
                .replace(&n.to_string(), &m.to_string())
                .parse::<usize>()
                .unwrap(),
            Button::Oct => format!("{:o}", value).parse::<usize>().unwrap(),
            Button::Bksp => value / 10,
        }
    }
}

fn read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();

    line.trim().to_string()
}

fn parse_buttons(line: &str) -> Vec<Button> {
    line
        .split_whitespace()
        .map(Button::from_string)
        .collect()
}

fn generate_button_sequences(buttons: &[Button], k: usize) -> impl Iterator<Item = Vec<&Button>> + '_ {
    (0..=k).flat_map(move |k| {(0..k).map(|_| buttons.iter()).multi_cartesian_product()})
}

fn apply_at_most_3_buttons(buttons: &[Button]) -> usize {
    let mut numbers = HashSet::new();
    for button_sequence in generate_button_sequences(buttons, 3) {
        let button_press_result =  button_sequence.iter().fold(0, |value, button| button.apply(value));
        numbers.insert(button_press_result);
    }

    numbers.iter().sum()
}

fn main() {
    let line = read_line();
    let buttons = parse_buttons(&line);
    let result = apply_at_most_3_buttons(&buttons);
    println!("{}", result)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_that_the_sum_of_values_can_be_obtained_from_at_most_3_button_presses_is_calculated() {
        let line = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string();
        let buttons = parse_buttons(&line);
        assert_eq!(apply_at_most_3_buttons(&buttons), 4268)
    }
}
