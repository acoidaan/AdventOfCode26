use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;
const SIDES: usize = 4;
const INFINITY: u64 = u64::MAX / 4;

type Distances = [[u64; SIDES]; SIDES];

struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

fn parse(input: &str) -> HashMap<u8, Room> {
    input
        .trim()
        .split("\n\n\n")
        .map(|block| {
            let sections: Vec<&str> = block.split("\n\n").collect();
            assert_eq!(
                sections.len(),
                3,
                "Cada habitación debería tener dos diagramas"
            );

            let name = sections[0]
                .strip_prefix("Room \"")
                .and_then(|text| text.strip_suffix("\":"))
                .expect("Nombre de habitación no válido")
                .as_bytes();
            assert_eq!(name.len(), 1, "El nombre debería ser un único carácter");

            let diagram = |section: &str| {
                section
                    .lines()
                    .map(|line| line.as_bytes().to_vec())
                    .collect()
            };

            (
                name[0],
                Room {
                    recursive: diagram(sections[1]),
                    mundane: diagram(sections[2]),
                },
            )
        })
        .collect()
}

fn boundary_openings(grid: &[Vec<u8>]) -> [(usize, usize); SIDES] {
    let size = grid.len();
    let find = |positions: Vec<(usize, usize)>| {
        let openings: Vec<(usize, usize)> = positions
            .into_iter()
            .filter(|&(row, column)| grid[row][column] == b'.')
            .collect();
        assert_eq!(openings.len(), 1, "Cada pared debería tener una abertura");
        openings[0]
    };

    [
        find((0..size).map(|column| (0, column)).collect()),
        find((0..size).map(|row| (row, size - 1)).collect()),
        find((0..size).map(|column| (size - 1, column)).collect()),
        find((0..size).map(|row| (row, 0)).collect()),
    ]
}

fn mundane_distances(grid: &[Vec<u8>]) -> Distances {
    let size = grid.len();
    let openings = boundary_openings(grid);
    let mut result = [[INFINITY; SIDES]; SIDES];

    for (source_side, &source) in openings.iter().enumerate() {
        let mut distances = vec![vec![None; size]; size];
        let mut pending = VecDeque::from([source]);
        distances[source.0][source.1] = Some(0_u64);

        while let Some((row, column)) = pending.pop_front() {
            let distance = distances[row][column].expect("La posición debería tener distancia");

            for (next_row, next_column) in [
                (row.wrapping_sub(1), column),
                (row + 1, column),
                (row, column.wrapping_sub(1)),
                (row, column + 1),
            ] {
                if next_row >= size
                    || next_column >= size
                    || grid[next_row][next_column] == b'#'
                    || distances[next_row][next_column].is_some()
                {
                    continue;
                }
                distances[next_row][next_column] = Some(distance + 1);
                pending.push_back((next_row, next_column));
            }
        }

        for (target_side, &(row, column)) in openings.iter().enumerate() {
            if let Some(distance) = distances[row][column] {
                result[source_side][target_side] = distance;
            }
        }
    }

    result
}

fn node_id(size: usize, row: usize, column: usize, side: usize) -> usize {
    (row * size + column) * SIDES + side
}

#[allow(clippy::needless_range_loop)]
fn recursive_distances(layout: &[Vec<u8>], room_distances: &HashMap<u8, Distances>) -> Distances {
    let size = layout.len();
    let node_count = size * size * SIDES;
    let mut result = [[INFINITY; SIDES]; SIDES];

    for source_side in 0..SIDES {
        let mut distances = vec![INFINITY; node_count];
        let mut pending = BinaryHeap::new();

        for offset in 0..size {
            let (row, column) = match source_side {
                UP => (0, offset),
                RIGHT => (offset, size - 1),
                DOWN => (size - 1, offset),
                LEFT => (offset, 0),
                _ => unreachable!(),
            };
            let node = node_id(size, row, column, source_side);
            distances[node] = 0;
            pending.push(Reverse((0_u64, node)));
        }

        while let Some(Reverse((distance, node))) = pending.pop() {
            if distance != distances[node] {
                continue;
            }

            let cell = node / SIDES;
            let side = node % SIDES;
            let row = cell / size;
            let column = cell % size;
            let internal = &room_distances[&layout[row][column]];

            for target_side in 0..SIDES {
                let cost = internal[side][target_side];
                if cost == INFINITY {
                    continue;
                }
                let target = node_id(size, row, column, target_side);
                let candidate = distance + cost;
                if candidate < distances[target] {
                    distances[target] = candidate;
                    pending.push(Reverse((candidate, target)));
                }
            }

            let neighbor = match side {
                UP if row > 0 => Some((row - 1, column, DOWN)),
                RIGHT if column + 1 < size => Some((row, column + 1, LEFT)),
                DOWN if row + 1 < size => Some((row + 1, column, UP)),
                LEFT if column > 0 => Some((row, column - 1, RIGHT)),
                _ => None,
            };

            if let Some((next_row, next_column, next_side)) = neighbor {
                let target = node_id(size, next_row, next_column, next_side);
                let candidate = distance + 1;
                if candidate < distances[target] {
                    distances[target] = candidate;
                    pending.push(Reverse((candidate, target)));
                }
            }
        }

        for target_side in 0..SIDES {
            result[source_side][target_side] = (0..size)
                .map(|offset| {
                    let (row, column) = match target_side {
                        UP => (0, offset),
                        RIGHT => (offset, size - 1),
                        DOWN => (size - 1, offset),
                        LEFT => (offset, 0),
                        _ => unreachable!(),
                    };
                    distances[node_id(size, row, column, target_side)]
                })
                .min()
                .expect("Cada lado debería contener habitaciones");
        }
    }

    result
}

fn shortest_path(input: &str, expansions: usize) -> u64 {
    let rooms = parse(input);
    let mut distances: HashMap<u8, Distances> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane_distances(&room.mundane)))
        .collect();

    for _ in 0..=expansions {
        distances = rooms
            .iter()
            .map(|(&name, room)| (name, recursive_distances(&room.recursive, &distances)))
            .collect();
    }

    distances[&b'T'][LEFT][RIGHT]
}

fn part1(input: &str) -> u64 {
    shortest_path(input, 8)
}

fn main() {
    let input = fs::read_to_string("inputs/day12.txt").expect("No se pudo leer inputs/day12.txt");

    let answer1 = part1(&input);

    println!("Parte 1: {answer1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn example_without_expansions() {
        assert_eq!(shortest_path(EXAMPLE, 0), 40);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 19_472_200);
    }
}
