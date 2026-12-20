use std::fs;

#[derive(Debug, PartialEq, Eq)]
enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

#[derive(Debug, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Operation {
    fn apply(&self, accumulator: i64) -> i64 {
        match self {
            Operation::Add(value) => accumulator + value,
            Operation::SubtractFrom(value) => value - accumulator,
        }
    }

    fn inverse_interval(&self, (start, end): (i128, i128)) -> (i128, i128) {
        match self {
            Operation::Add(value) => (start - *value as i128, end - *value as i128),
            Operation::SubtractFrom(value) => (*value as i128 - end, *value as i128 - start),
        }
    }
}

impl Condition {
    fn matches(&self, accumulator: i64) -> bool {
        match self {
            Condition::LessThan(value) => accumulator < *value,
            Condition::GreaterThan(value) => accumulator > *value,
        }
    }

    fn restrict(&self, (start, end): (i128, i128), matches: bool) -> Option<(i128, i128)> {
        let threshold = match self {
            Condition::LessThan(value) | Condition::GreaterThan(value) => *value as i128,
        };
        let restricted = match (self, matches) {
            (Condition::LessThan(_), true) => (start, end.min(threshold - 1)),
            (Condition::LessThan(_), false) => (start.max(threshold), end),
            (Condition::GreaterThan(_), true) => (start.max(threshold + 1), end),
            (Condition::GreaterThan(_), false) => (start, end.min(threshold)),
        };

        (restricted.0 <= restricted.1).then_some(restricted)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, accumulator: i64) -> i64 {
        if self
            .condition
            .as_ref()
            .is_none_or(|condition| condition.matches(accumulator))
        {
            self.operation.apply(accumulator)
        } else {
            accumulator
        }
    }
}

fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (operation, condition) = line
                .split_once(" if ")
                .map_or((line, None), |(operation, condition)| {
                    (operation, Some(condition))
                });

            let operation = if let Some(value) = operation.strip_prefix("acc = acc + ") {
                Operation::Add(value.parse().expect("Valor de suma no válido"))
            } else {
                let value = operation
                    .strip_prefix("acc = ")
                    .and_then(|text| text.strip_suffix(" - acc"))
                    .expect("Instrucción de resta no válida");
                Operation::SubtractFrom(value.parse().expect("Valor de resta no válido"))
            };

            let condition = condition.map(|condition| {
                if let Some(value) = condition.strip_prefix("acc < ") {
                    Condition::LessThan(value.parse().expect("Condición no válida"))
                } else {
                    let value = condition
                        .strip_prefix("acc > ")
                        .expect("Operador de condición no válido");
                    Condition::GreaterThan(value.parse().expect("Condición no válida"))
                }
            });

            Instruction {
                operation,
                condition,
            }
        })
        .collect()
}

fn part1(input: &str) -> i64 {
    parse(input).iter().fold(2026, |accumulator, instruction| {
        instruction.execute(accumulator)
    })
}

fn merge_intervals(mut intervals: Vec<(i128, i128)>) -> Vec<(i128, i128)> {
    intervals.sort_unstable();
    let mut merged: Vec<(i128, i128)> = Vec::new();

    for interval in intervals {
        if let Some(last) = merged.last_mut()
            && interval.0 <= last.1 + 1
        {
            last.1 = last.1.max(interval.1);
        } else {
            merged.push(interval);
        }
    }

    merged
}

fn part2(input: &str) -> u128 {
    let instructions = parse(input);
    let mut intervals = vec![(2026_i128, 2026_i128)];

    for instruction in instructions.iter().rev() {
        let mut previous = Vec::new();

        for &output in &intervals {
            let transformed = instruction.operation.inverse_interval(output);
            match &instruction.condition {
                None => previous.push(transformed),
                Some(condition) => {
                    if let Some(interval) = condition.restrict(transformed, true) {
                        previous.push(interval);
                    }
                    if let Some(interval) = condition.restrict(output, false) {
                        previous.push(interval);
                    }
                }
            }
        }

        intervals = merge_intervals(previous);
    }

    intervals
        .iter()
        .map(|&(start, end)| (end - start + 1) as u128)
        .sum()
}

fn main() {
    let input = fs::read_to_string("inputs/day11.txt").expect("No se pudo leer inputs/day11.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn executes_instructions() {
        let instructions = parse("acc = acc + -3\nacc = 93 - acc\n");
        let accumulator = instructions.iter().fold(11, |accumulator, instruction| {
            instruction.execute(accumulator)
        });

        assert_eq!(accumulator, 85);
    }

    #[test]
    fn respects_conditions() {
        let instruction = &parse("acc = acc + 10 if acc < 100\n")[0];

        assert_eq!(instruction.execute(90), 100);
        assert_eq!(instruction.execute(100), 100);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
