use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

fn parse(input: &str) -> Vec<Vec<Vec<u8>>> {
    input
        .trim()
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .map(|line| line.as_bytes().to_vec())
                .collect()
        })
        .collect()
}

fn shortest_path_to_shelter(region: &[Vec<u8>], start: (usize, usize)) -> u64 {
    let rows = region.len();
    let columns = region[0].len();
    let mut distances = vec![vec![None; columns]; rows];
    let mut pending = VecDeque::from([start]);
    distances[start.0][start.1] = Some(0_u64);

    while let Some((row, column)) = pending.pop_front() {
        let distance = distances[row][column].expect("La posición debería tener una distancia");
        if region[row][column] == b'S' {
            return distance;
        }

        for (next_row, next_column) in [
            (row.wrapping_sub(1), column),
            (row + 1, column),
            (row, column.wrapping_sub(1)),
            (row, column + 1),
        ] {
            if next_row >= rows
                || next_column >= columns
                || region[next_row][next_column] == b'#'
                || distances[next_row][next_column].is_some()
            {
                continue;
            }

            distances[next_row][next_column] = Some(distance + 1);
            pending.push_back((next_row, next_column));
        }
    }

    panic!("El robot no puede alcanzar ningún refugio");
}

fn minimum_instructions(region: &[Vec<u8>]) -> u64 {
    let mut total = 0;

    for (row, line) in region.iter().enumerate() {
        for (column, &tile) in line.iter().enumerate() {
            if tile == b'@' {
                total += shortest_path_to_shelter(region, (row, column));
            }
        }
    }

    total
}

fn part1(input: &str) -> u64 {
    parse(input)
        .iter()
        .map(|region| minimum_instructions(region))
        .product()
}

struct RobotArea {
    start: usize,
    shelter: usize,
    transitions: Vec<[usize; 4]>,
    distances: Vec<u64>,
}

fn robot_areas(region: &[Vec<u8>]) -> Vec<RobotArea> {
    let rows = region.len();
    let columns = region[0].len();
    let mut visited = vec![vec![false; columns]; rows];
    let mut areas = Vec::new();

    for start_row in 0..rows {
        for start_column in 0..columns {
            if region[start_row][start_column] == b'#' || visited[start_row][start_column] {
                continue;
            }

            let mut cells = Vec::new();
            let mut pending = VecDeque::from([(start_row, start_column)]);
            visited[start_row][start_column] = true;

            while let Some((row, column)) = pending.pop_front() {
                cells.push((row, column));

                for (next_row, next_column) in [
                    (row.wrapping_sub(1), column),
                    (row + 1, column),
                    (row, column.wrapping_sub(1)),
                    (row, column + 1),
                ] {
                    if next_row >= rows
                        || next_column >= columns
                        || region[next_row][next_column] == b'#'
                        || visited[next_row][next_column]
                    {
                        continue;
                    }
                    visited[next_row][next_column] = true;
                    pending.push_back((next_row, next_column));
                }
            }

            let indices: HashMap<(usize, usize), usize> = cells
                .iter()
                .copied()
                .enumerate()
                .map(|(index, position)| (position, index))
                .collect();
            let robots: Vec<usize> = cells
                .iter()
                .enumerate()
                .filter_map(|(index, &(row, column))| {
                    (region[row][column] == b'@').then_some(index)
                })
                .collect();
            let shelters: Vec<usize> = cells
                .iter()
                .enumerate()
                .filter_map(|(index, &(row, column))| {
                    (region[row][column] == b'S').then_some(index)
                })
                .collect();

            assert_eq!(robots.len(), 1, "Cada área debería tener un robot");
            assert_eq!(shelters.len(), 1, "Cada área debería tener un refugio");

            let transitions: Vec<[usize; 4]> = cells
                .iter()
                .enumerate()
                .map(|(index, &(row, column))| {
                    [
                        (row.wrapping_sub(1), column),
                        (row + 1, column),
                        (row, column.wrapping_sub(1)),
                        (row, column + 1),
                    ]
                    .map(|position| indices.get(&position).copied().unwrap_or(index))
                })
                .collect();
            let mut distances = vec![u64::MAX; cells.len()];
            let mut pending = VecDeque::from([shelters[0]]);
            distances[shelters[0]] = 0;

            while let Some(position) = pending.pop_front() {
                for &neighbor in &transitions[position] {
                    if distances[neighbor] == u64::MAX {
                        distances[neighbor] = distances[position] + 1;
                        pending.push_back(neighbor);
                    }
                }
            }

            areas.push(RobotArea {
                start: robots[0],
                shelter: shelters[0],
                transitions,
                distances,
            });
        }
    }

    areas
}

fn broadcast_instructions(region: &[Vec<u8>]) -> u64 {
    let areas = robot_areas(region);
    let start: Vec<usize> = areas.iter().map(|area| area.start).collect();
    let goal: Vec<usize> = areas.iter().map(|area| area.shelter).collect();
    let heuristic = |state: &[usize]| {
        state
            .iter()
            .enumerate()
            .map(|(index, &position)| areas[index].distances[position])
            .max()
            .unwrap_or(0)
    };
    let mut best = HashMap::from([(start.clone(), 0_u64)]);
    let mut pending = BinaryHeap::from([Reverse((heuristic(&start), 0_u64, start))]);

    while let Some(Reverse((_, instructions, state))) = pending.pop() {
        if best.get(&state) != Some(&instructions) {
            continue;
        }
        if state == goal {
            return instructions;
        }

        for direction in 0..4 {
            let next: Vec<usize> = state
                .iter()
                .enumerate()
                .map(|(index, &position)| areas[index].transitions[position][direction])
                .collect();
            let next_instructions = instructions + 1;

            if next == state
                || best
                    .get(&next)
                    .is_some_and(|&known| known <= next_instructions)
            {
                continue;
            }

            best.insert(next.clone(), next_instructions);
            pending.push(Reverse((
                next_instructions + heuristic(&next),
                next_instructions,
                next,
            )));
        }
    }

    panic!("No existe una secuencia de instrucciones válida");
}

fn part2(input: &str) -> u64 {
    parse(input)
        .iter()
        .map(|region| broadcast_instructions(region))
        .product()
}

fn main() {
    let input = fs::read_to_string("inputs/day10.txt").expect("No se pudo leer inputs/day10.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn example_region_totals() {
        let regions = parse(EXAMPLE);

        assert_eq!(minimum_instructions(&regions[0]), 28);
        assert_eq!(minimum_instructions(&regions[1]), 36);
        assert_eq!(minimum_instructions(&regions[2]), 48);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 48_384);
    }

    #[test]
    fn example_broadcast_totals() {
        let regions = parse(EXAMPLE);

        assert_eq!(broadcast_instructions(&regions[0]), 21);
        assert_eq!(broadcast_instructions(&regions[1]), 16);
        assert_eq!(broadcast_instructions(&regions[2]), 34);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 11_424);
    }
}
