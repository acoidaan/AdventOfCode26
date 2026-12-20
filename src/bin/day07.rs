use std::collections::{BTreeMap, HashMap, HashSet, hash_map::Entry};
use std::fs;

#[derive(Debug, PartialEq, Eq)]
enum Rule {
    At {
        location: String,
        coordinates: (i64, i64),
    },
    Offset {
        location: String,
        origin: String,
        dx: i64,
        dy: i64,
    },
    Between {
        middle: String,
        first: String,
        second: String,
    },
}

fn parse_coordinates(text: &str) -> (i64, i64) {
    let (x, y) = text
        .split_once(',')
        .expect("Las coordenadas deberían contener una coma");

    (
        x.parse().expect("Coordenada X no válida"),
        y.parse().expect("Coordenada Y no válida"),
    )
}

fn parse(input: &str) -> Vec<Rule> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (location, description) = line
                .split_once(" is ")
                .expect("Cada instrucción debería contener ' is '");

            if let Some(coordinates) = description.strip_prefix("at ") {
                Rule::At {
                    location: location.to_owned(),
                    coordinates: parse_coordinates(coordinates),
                }
            } else if let Some(locations) = description.strip_prefix("between ") {
                let (first, second) = locations
                    .split_once(" and ")
                    .expect("La regla 'between' debería contener ' and '");
                Rule::Between {
                    middle: location.to_owned(),
                    first: first.to_owned(),
                    second: second.to_owned(),
                }
            } else {
                let (offset, origin) = description
                    .split_once(" from ")
                    .expect("La regla relativa debería contener ' from '");
                let (dx, dy) = parse_coordinates(offset);
                Rule::Offset {
                    location: location.to_owned(),
                    origin: origin.to_owned(),
                    dx,
                    dy,
                }
            }
        })
        .collect()
}

fn set_coordinates(
    known: &mut HashMap<String, (i64, i64)>,
    location: &str,
    coordinates: (i64, i64),
) -> bool {
    match known.entry(location.to_owned()) {
        Entry::Vacant(entry) => {
            entry.insert(coordinates);
            true
        }
        Entry::Occupied(entry) => {
            assert_eq!(
                *entry.get(),
                coordinates,
                "Coordenadas contradictorias para {location}"
            );
            false
        }
    }
}

fn solve(input: &str) -> HashMap<String, (i64, i64)> {
    let rules = parse(input);
    let mut known = HashMap::new();

    loop {
        let mut changed = false;

        for rule in &rules {
            match rule {
                Rule::At {
                    location,
                    coordinates,
                } => {
                    changed |= set_coordinates(&mut known, location, *coordinates);
                }
                Rule::Offset {
                    location,
                    origin,
                    dx,
                    dy,
                } => match (known.get(location).copied(), known.get(origin).copied()) {
                    (None, Some((x, y))) => {
                        changed |= set_coordinates(&mut known, location, (x + dx, y + dy));
                    }
                    (Some((x, y)), None) => {
                        changed |= set_coordinates(&mut known, origin, (x - dx, y - dy));
                    }
                    (Some((x, y)), Some((origin_x, origin_y))) => {
                        assert_eq!((x, y), (origin_x + dx, origin_y + dy));
                    }
                    (None, None) => {}
                },
                Rule::Between {
                    middle,
                    first,
                    second,
                } => {
                    let middle_coordinates = known.get(middle).copied();
                    let first_coordinates = known.get(first).copied();
                    let second_coordinates = known.get(second).copied();

                    match (middle_coordinates, first_coordinates, second_coordinates) {
                        (None, Some((first_x, first_y)), Some((second_x, second_y))) => {
                            changed |= set_coordinates(
                                &mut known,
                                middle,
                                ((first_x + second_x) / 2, (first_y + second_y) / 2),
                            );
                        }
                        (Some((middle_x, middle_y)), None, Some((second_x, second_y))) => {
                            changed |= set_coordinates(
                                &mut known,
                                first,
                                (2 * middle_x - second_x, 2 * middle_y - second_y),
                            );
                        }
                        (Some((middle_x, middle_y)), Some((first_x, first_y)), None) => {
                            changed |= set_coordinates(
                                &mut known,
                                second,
                                (2 * middle_x - first_x, 2 * middle_y - first_y),
                            );
                        }
                        (
                            Some((middle_x, middle_y)),
                            Some((first_x, first_y)),
                            Some((second_x, second_y)),
                        ) => {
                            assert_eq!(
                                (2 * middle_x, 2 * middle_y),
                                (first_x + second_x, first_y + second_y)
                            );
                        }
                        _ => {}
                    }
                }
            }
        }

        if !changed {
            return known;
        }
    }
}

#[derive(Default)]
struct LinearRow {
    coefficients: BTreeMap<usize, i64>,
    rhs: (i64, i64),
}

fn modular_power(mut base: i64, mut exponent: i64, modulus: i64) -> i64 {
    let mut result = 1;

    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result * base % modulus;
        }
        base = base * base % modulus;
        exponent /= 2;
    }

    result
}

fn add_coefficient(row: &mut LinearRow, column: usize, coefficient: i64, modulus: i64) {
    let value =
        (row.coefficients.get(&column).copied().unwrap_or(0) + coefficient).rem_euclid(modulus);

    if value == 0 {
        row.coefficients.remove(&column);
    } else {
        row.coefficients.insert(column, value);
    }
}

fn solve_target_modulo(rules: &[Rule], target: &str, modulus: i64) -> (i64, i64) {
    let mut locations = HashSet::new();

    for rule in rules {
        match rule {
            Rule::At { location, .. } => {
                locations.insert(location.clone());
            }
            Rule::Offset {
                location, origin, ..
            } => {
                locations.insert(location.clone());
                locations.insert(origin.clone());
            }
            Rule::Between {
                middle,
                first,
                second,
            } => {
                locations.insert(middle.clone());
                locations.insert(first.clone());
                locations.insert(second.clone());
            }
        }
    }

    let mut locations: Vec<String> = locations.into_iter().collect();
    locations.sort();
    locations.retain(|location| location != target);
    locations.push(target.to_owned());

    let columns: HashMap<&str, usize> = locations
        .iter()
        .enumerate()
        .map(|(index, location)| (location.as_str(), index))
        .collect();
    let target_column = columns[target];
    let mut pivots: HashMap<usize, LinearRow> = HashMap::new();

    for rule in rules {
        let mut row = LinearRow::default();

        match rule {
            Rule::At {
                location,
                coordinates,
            } => {
                add_coefficient(&mut row, columns[location.as_str()], 1, modulus);
                row.rhs = (
                    coordinates.0.rem_euclid(modulus),
                    coordinates.1.rem_euclid(modulus),
                );
            }
            Rule::Offset {
                location,
                origin,
                dx,
                dy,
            } => {
                add_coefficient(&mut row, columns[location.as_str()], 1, modulus);
                add_coefficient(&mut row, columns[origin.as_str()], -1, modulus);
                row.rhs = (dx.rem_euclid(modulus), dy.rem_euclid(modulus));
            }
            Rule::Between {
                middle,
                first,
                second,
            } => {
                add_coefficient(&mut row, columns[middle.as_str()], 2, modulus);
                add_coefficient(&mut row, columns[first.as_str()], -1, modulus);
                add_coefficient(&mut row, columns[second.as_str()], -1, modulus);
            }
        }

        loop {
            let Some((&pivot_column, &pivot_value)) = row.coefficients.first_key_value() else {
                assert_eq!(
                    row.rhs,
                    (0, 0),
                    "El sistema de ecuaciones es contradictorio"
                );
                break;
            };

            row.coefficients.remove(&pivot_column);

            if let Some(pivot) = pivots.get(&pivot_column) {
                for (&column, &coefficient) in &pivot.coefficients {
                    add_coefficient(
                        &mut row,
                        column,
                        -pivot_value * coefficient % modulus,
                        modulus,
                    );
                }
                row.rhs.0 = (row.rhs.0 - pivot_value * pivot.rhs.0 % modulus).rem_euclid(modulus);
                row.rhs.1 = (row.rhs.1 - pivot_value * pivot.rhs.1 % modulus).rem_euclid(modulus);
            } else {
                let inverse = modular_power(pivot_value, modulus - 2, modulus);

                for coefficient in row.coefficients.values_mut() {
                    *coefficient = *coefficient * inverse % modulus;
                }
                row.rhs.0 = row.rhs.0 * inverse % modulus;
                row.rhs.1 = row.rhs.1 * inverse % modulus;

                if pivot_column == target_column {
                    let signed = |value: i64| {
                        if value > modulus / 2 {
                            value - modulus
                        } else {
                            value
                        }
                    };
                    return (signed(row.rhs.0), signed(row.rhs.1));
                }

                pivots.insert(pivot_column, row);
                break;
            }
        }
    }

    panic!("No se pudieron calcular las coordenadas de {target}");
}

fn linear_coordinates_of(input: &str, name: &str) -> (i64, i64) {
    let rules = parse(input);
    let first = solve_target_modulo(&rules, name, 1_000_000_007);
    let second = solve_target_modulo(&rules, name, 1_000_000_009);

    assert_eq!(first, second, "Los resultados modulares deberían coincidir");
    first
}

fn coordinates_of(input: &str, name: &str) -> (i64, i64) {
    solve(input)
        .get(name)
        .copied()
        .unwrap_or_else(|| panic!("No se pudieron calcular las coordenadas de {name}"))
}

fn part1(input: &str) -> (i64, i64) {
    coordinates_of(input, "SHOVEL")
}

fn part2(input: &str) -> (i64, i64) {
    linear_coordinates_of(input, "X")
}

fn main() {
    let input = fs::read_to_string("inputs/day07.txt").expect("No se pudo leer inputs/day07.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {},{}", answer1.0, answer1.1);
    println!("Parte 2: {},{}", answer2.0, answer2.1);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn parse_rules() {
        assert_eq!(
            parse("A is at 10,20\nB is +3,-4 from A\nC is between A and B\n"),
            vec![
                Rule::At {
                    location: "A".to_owned(),
                    coordinates: (10, 20),
                },
                Rule::Offset {
                    location: "B".to_owned(),
                    origin: "A".to_owned(),
                    dx: 3,
                    dy: -4,
                },
                Rule::Between {
                    middle: "C".to_owned(),
                    first: "A".to_owned(),
                    second: "B".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), (10_185, 13_797));
    }

    #[test]
    fn solves_rules_backwards() {
        let input = "\
A is at 10,20
M is between A and X
M is at 12,23
";

        assert_eq!(coordinates_of(input, "X"), (14, 26));
    }

    #[test]
    fn solves_simultaneous_equations() {
        let input = "\
W is between G and X
W is between K and G
K is at 14,26
";

        assert_eq!(linear_coordinates_of(input, "X"), (14, 26));
    }
}
