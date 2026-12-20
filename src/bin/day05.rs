use std::collections::{HashSet, VecDeque};
use std::fs;

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append(String),
    Multiply(u64),
    Divide(u64),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(digits) => {
                if value == 0 {
                    digits.parse().expect("El botón debería contener un número")
                } else {
                    format!("{value}{digits}")
                        .parse()
                        .expect("El resultado debería ser un número válido")
                }
            }
            Button::Multiply(factor) => value * factor,
            Button::Divide(divisor) => value / divisor,
            Button::Replace { from, to } => value
                .to_string()
                .replace(from, to)
                .parse()
                .expect("El reemplazo debería producir un número válido"),
            Button::Octal => format!("{value:o}")
                .parse()
                .expect("La representación octal debería ser un número válido"),
            Button::Backspace => value / 10,
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| {
            let label = token
                .strip_prefix('[')
                .and_then(|text| text.strip_suffix(']'))
                .expect("Cada botón debería estar entre corchetes");

            if label == "oct" {
                Button::Octal
            } else if label == "bksp" {
                Button::Backspace
            } else if let Some(factor) = label.strip_prefix('*') {
                Button::Multiply(factor.parse().expect("Multiplicador no válido"))
            } else if let Some(divisor) = label.strip_prefix('/') {
                Button::Divide(divisor.parse().expect("Divisor no válido"))
            } else if let Some((from, to)) = label.split_once("->") {
                Button::Replace {
                    from: from.to_owned(),
                    to: to.to_owned(),
                }
            } else {
                Button::Append(label.to_owned())
            }
        })
        .collect()
}

fn part1(input: &str) -> u64 {
    let buttons = parse(input);
    let mut reachable = HashSet::from([0_u64]);
    let mut frontier = HashSet::from([0_u64]);

    for _ in 0..3 {
        let mut next = HashSet::new();

        for &value in &frontier {
            for button in &buttons {
                next.insert(button.apply(value));
            }
        }

        reachable.extend(next.iter().copied());
        frontier = next;
    }

    reachable.into_iter().sum()
}

fn part2(input: &str) -> u64 {
    const MAX_DISPLAY_VALUE: u64 = 9999;

    let buttons = parse(input);
    let mut reachable = HashSet::from([0_u64]);
    let mut pending = VecDeque::from([0_u64]);

    while let Some(value) = pending.pop_front() {
        for button in &buttons {
            let candidate = button.apply(value);
            let next = if candidate > MAX_DISPLAY_VALUE {
                value
            } else {
                candidate
            };

            if reachable.insert(next) {
                pending.push_back(next);
            }
        }
    }

    reachable.into_iter().sum()
}

fn main() {
    let input = fs::read_to_string("inputs/day05.txt").expect("No se pudo leer inputs/day05.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn parse_buttons() {
        assert_eq!(
            parse(EXAMPLE),
            vec![
                Button::Append("9".to_owned()),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace {
                    from: "1".to_owned(),
                    to: "9".to_owned(),
                },
                Button::Octal,
                Button::Backspace,
            ]
        );
    }

    #[test]
    fn apply_buttons() {
        assert_eq!(Button::Append("3".to_owned()).apply(0), 3);
        assert_eq!(Button::Append("3".to_owned()).apply(3), 33);
        assert_eq!(Button::Multiply(11).apply(123), 1353);
        assert_eq!(Button::Divide(7).apply(118), 16);
        assert_eq!(
            Button::Replace {
                from: "1".to_owned(),
                to: "8".to_owned(),
            }
            .apply(101),
            808
        );
        assert_eq!(Button::Octal.apply(123), 173);
        assert_eq!(Button::Octal.apply(173), 255);
        assert_eq!(Button::Backspace.apply(26), 2);
        assert_eq!(Button::Backspace.apply(2), 0);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 35_332_647);
    }
}
