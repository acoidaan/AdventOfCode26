use std::fs;

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

const SHAPES: [(char, u8, u64); 6] = [
    ('|', UP | DOWN, 2),
    ('-', LEFT | RIGHT, 3),
    ('F', DOWN | RIGHT, 5),
    ('7', DOWN | LEFT, 7),
    ('L', UP | RIGHT, 11),
    ('J', UP | LEFT, 13),
];

const ALL_SHAPES: u8 = (1 << SHAPES.len()) - 1;

fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|tile| match tile {
                    '#' => 0,
                    '.' => ALL_SHAPES,
                    _ => {
                        let shape = SHAPES
                            .iter()
                            .position(|&(symbol, _, _)| symbol == tile)
                            .unwrap_or_else(|| panic!("Tesela desconocida: {tile}"));
                        1 << shape
                    }
                })
                .collect()
        })
        .collect()
}

fn has_support(domain: u8, direction: u8, connected: bool) -> bool {
    if domain == 0 {
        return !connected;
    }

    SHAPES.iter().enumerate().any(|(index, &(_, mask, _))| {
        domain & (1 << index) != 0 && (mask & direction != 0) == connected
    })
}

fn reduce_locally(domains: &mut [Vec<u8>]) -> Option<bool> {
    let rows = domains.len();
    let columns = domains[0].len();
    let mut changed = false;

    for row in 0..rows {
        for column in 0..columns {
            let domain = domains[row][column];
            if domain == 0 {
                continue;
            }

            let neighbors = [
                (row.checked_sub(1).map(|r| domains[r][column]), UP, DOWN),
                (
                    (column + 1 < columns).then(|| domains[row][column + 1]),
                    RIGHT,
                    LEFT,
                ),
                ((row + 1 < rows).then(|| domains[row + 1][column]), DOWN, UP),
                (column.checked_sub(1).map(|c| domains[row][c]), LEFT, RIGHT),
            ];
            let mut reduced = 0;

            for (shape, &(_, mask, _)) in SHAPES.iter().enumerate() {
                if domain & (1 << shape) == 0 {
                    continue;
                }

                let valid = neighbors.iter().all(|&(neighbor, direction, opposite)| {
                    let connected = mask & direction != 0;
                    has_support(neighbor.unwrap_or(0), opposite, connected)
                });

                if valid {
                    reduced |= 1 << shape;
                }
            }

            if reduced == 0 {
                return None;
            }
            if reduced != domain {
                domains[row][column] = reduced;
                changed = true;
            }
        }
    }

    Some(changed)
}

fn deduce(mut domains: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    while reduce_locally(&mut domains).expect("La placa contiene trazas incompatibles") {}
    domains
}

fn always_connects(domain: u8, direction: u8) -> bool {
    SHAPES
        .iter()
        .enumerate()
        .filter(|(shape, _)| domain & (1 << shape) != 0)
        .all(|(_, &(_, mask, _))| mask & direction != 0)
}

struct DisjointSet {
    parents: Vec<usize>,
    sizes: Vec<usize>,
}

impl DisjointSet {
    fn new(length: usize) -> Self {
        Self {
            parents: (0..length).collect(),
            sizes: vec![1; length],
        }
    }

    fn find(&mut self, value: usize) -> usize {
        if self.parents[value] != value {
            self.parents[value] = self.find(self.parents[value]);
        }
        self.parents[value]
    }

    fn union(&mut self, first: usize, second: usize) -> bool {
        let mut first = self.find(first);
        let mut second = self.find(second);
        if first == second {
            return false;
        }
        if self.sizes[first] < self.sizes[second] {
            std::mem::swap(&mut first, &mut second);
        }
        self.parents[second] = first;
        self.sizes[first] += self.sizes[second];
        true
    }
}

struct ForcedComponents {
    roots: Vec<usize>,
    sizes: Vec<usize>,
    complete_cycle: bool,
}

#[allow(clippy::needless_range_loop)]
fn forced_components(domains: &[Vec<u8>]) -> Option<ForcedComponents> {
    let rows = domains.len();
    let columns = domains[0].len();
    let trace_count = domains
        .iter()
        .flatten()
        .filter(|&&domain| domain != 0)
        .count();
    let mut sets = DisjointSet::new(rows * columns);

    for row in 0..rows {
        for column in 0..columns {
            let domain = domains[row][column];
            if domain == 0 {
                continue;
            }
            let current = row * columns + column;

            for (neighbor, direction) in [((row + 1, column), DOWN), ((row, column + 1), RIGHT)] {
                if neighbor.0 >= rows
                    || neighbor.1 >= columns
                    || !always_connects(domain, direction)
                {
                    continue;
                }

                let next = neighbor.0 * columns + neighbor.1;
                if !sets.union(current, next) {
                    let root = sets.find(current);
                    let size = sets.sizes[root];
                    return (size == trace_count).then(|| ForcedComponents {
                        roots: Vec::new(),
                        sizes: Vec::new(),
                        complete_cycle: true,
                    });
                }
            }
        }
    }

    let roots: Vec<usize> = (0..rows * columns).map(|index| sets.find(index)).collect();
    Some(ForcedComponents {
        roots,
        sizes: sets.sizes,
        complete_cycle: false,
    })
}

#[allow(clippy::needless_range_loop)]
fn eliminate_premature_cycles(domains: &mut [Vec<u8>]) -> Option<bool> {
    let rows = domains.len();
    let columns = domains[0].len();
    let trace_count = domains
        .iter()
        .flatten()
        .filter(|&&domain| domain != 0)
        .count();
    let components = forced_components(domains)?;

    if components.complete_cycle {
        return Some(false);
    }

    let mut changed = false;
    for row in 0..rows {
        for column in 0..columns {
            let domain = domains[row][column];
            if domain == 0 || domain.count_ones() == 1 {
                continue;
            }

            let current = row * columns + column;
            let directions = [
                (row.wrapping_sub(1), column, UP),
                (row, column + 1, RIGHT),
                (row + 1, column, DOWN),
                (row, column.wrapping_sub(1), LEFT),
            ];
            let mut reduced = domain;

            for (shape, &(_, mask, _)) in SHAPES.iter().enumerate() {
                let shape_bit = 1 << shape;
                if domain & shape_bit == 0 {
                    continue;
                }

                let mut roots = vec![components.roots[current]];
                for &(neighbor_row, neighbor_column, direction) in &directions {
                    if mask & direction == 0 || always_connects(domain, direction) {
                        continue;
                    }
                    let neighbor = neighbor_row * columns + neighbor_column;
                    roots.push(components.roots[neighbor]);
                }

                let original_length = roots.len();
                roots.sort_unstable();
                roots.dedup();
                let closes_cycle = roots.len() != original_length;
                let component_size: usize = roots.iter().map(|&root| components.sizes[root]).sum();

                if closes_cycle && component_size < trace_count {
                    reduced &= !shape_bit;
                }
            }

            if reduced == 0 {
                return None;
            }
            if reduced != domain {
                domains[row][column] = reduced;
                changed = true;
            }
        }
    }

    Some(changed)
}

fn propagate(domains: &mut [Vec<u8>]) -> bool {
    loop {
        let Some(local_change) = reduce_locally(domains) else {
            return false;
        };
        let Some(cycle_change) = eliminate_premature_cycles(domains) else {
            return false;
        };

        if !local_change && !cycle_change {
            return true;
        }
    }
}

fn complete_board(mut domains: Vec<Vec<u8>>) -> Option<Vec<Vec<u8>>> {
    if !propagate(&mut domains) {
        return None;
    }

    let choice = domains
        .iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .map(move |(column, &domain)| (domain.count_ones(), row, column, domain))
        })
        .filter(|&(count, _, _, _)| count > 1)
        .min();

    let Some((_, row, column, domain)) = choice else {
        return Some(domains);
    };

    for shape in 0..SHAPES.len() {
        let shape_bit = 1 << shape;
        if domain & shape_bit == 0 {
            continue;
        }

        let mut candidate = domains.clone();
        candidate[row][column] = shape_bit;
        if let Some(solution) = complete_board(candidate) {
            return Some(solution);
        }
    }

    None
}

fn print_time(domains: &[Vec<u8>]) -> u64 {
    let mut total = 0;

    for (row, line) in domains.iter().enumerate() {
        for (column, &domain) in line.iter().enumerate() {
            if domain.count_ones() != 1 {
                continue;
            }

            let shape = domain.trailing_zeros() as usize;
            let position_factor = 1 + row as u64 + 1000 * column as u64;
            total += SHAPES[shape].2 * position_factor;
        }
    }

    total
}

fn part1(input: &str) -> u64 {
    print_time(&deduce(parse(input)))
}

fn part2(input: &str) -> u64 {
    let solution = complete_board(parse(input)).expect("La placa debería tener una solución");
    print_time(&solution)
}

fn main() {
    let input = fs::read_to_string("inputs/day09.txt").expect("No se pudo leer inputs/day09.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const SMALL: &str = "\
F-7
|#|
L-J
";

    const LARGE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 290_521);
    }

    #[test]
    fn complete_small_board() {
        assert_eq!(part1(SMALL), 50_104);
    }

    #[test]
    fn larger_example() {
        assert_eq!(part1(LARGE), 1_853_455);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 662_985);
    }

    #[test]
    fn larger_example_part2() {
        assert_eq!(part2(LARGE), 2_663_193);
    }
}
