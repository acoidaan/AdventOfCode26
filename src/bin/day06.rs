use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};
use std::fs;

fn parse(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut connections: HashMap<u64, HashSet<u64>> = HashMap::new();

    for line in input.lines().filter(|line| !line.is_empty()) {
        let (source, destinations) = line
            .split_once('-')
            .expect("Cada línea debería contener un guion");
        let source = source.parse().expect("ID de luz no válido");

        for destination in destinations.split(',') {
            let destination = destination.parse().expect("ID de luz no válido");
            connections.entry(source).or_default().insert(destination);
            connections.entry(destination).or_default().insert(source);
        }
    }

    connections
}

fn distances_from(start: u64, connections: &HashMap<u64, HashSet<u64>>) -> HashMap<u64, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut pending = VecDeque::from([start]);

    while let Some(current) = pending.pop_front() {
        let next_distance = distances[&current] + 1;

        for &neighbor in &connections[&current] {
            if let Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(next_distance);
                pending.push_back(neighbor);
            }
        }
    }

    distances
}

fn find_corners(connections: &HashMap<u64, HashSet<u64>>) -> Vec<u64> {
    let corners: Vec<u64> = connections
        .iter()
        .filter_map(|(&light, neighbors)| (neighbors.len() == 2).then_some(light))
        .collect();

    assert_eq!(
        corners.len(),
        4,
        "La cuadrícula debería tener cuatro esquinas"
    );

    corners
}

fn grid_coordinates(connections: &HashMap<u64, HashSet<u64>>) -> HashMap<u64, (i64, i64)> {
    let corners = find_corners(connections);
    let origin = corners[0];
    let from_origin = distances_from(origin, connections);
    let side_corner = corners
        .iter()
        .copied()
        .filter(|&corner| corner != origin)
        .min_by_key(|corner| from_origin[corner])
        .expect("Debería existir una esquina adyacente");
    let side_length = from_origin[&side_corner];
    let from_side = distances_from(side_corner, connections);

    connections
        .keys()
        .map(|&light| {
            let x = (from_origin[&light] + side_length - from_side[&light]) / 2;
            let y = from_origin[&light] - x;
            (light, (x as i64, y as i64))
        })
        .collect()
}

fn part1(input: &str) -> u64 {
    let connections = parse(input);
    let corners = find_corners(&connections);
    let corner_distances: Vec<HashMap<u64, usize>> = corners
        .iter()
        .map(|&corner| distances_from(corner, &connections))
        .collect();

    connections
        .keys()
        .copied()
        .min_by_key(|light| {
            corner_distances
                .iter()
                .map(|distances| distances[light])
                .max()
                .expect("Debería haber distancias a las esquinas")
        })
        .expect("La cuadrícula debería contener luces")
}

fn locate_light(input: &str, anchors: &[(u64, (i64, i64)); 3], target: u64) -> (i64, i64) {
    let connections = parse(input);
    let coordinates = grid_coordinates(&connections);

    for swap_axes in [false, true] {
        for x_sign in [-1, 1] {
            for y_sign in [-1, 1] {
                let orient = |(x, y): (i64, i64)| {
                    let (x, y) = if swap_axes { (y, x) } else { (x, y) };
                    (x * x_sign, y * y_sign)
                };

                let first = orient(coordinates[&anchors[0].0]);
                let offset = (anchors[0].1.0 - first.0, anchors[0].1.1 - first.1);
                let matches = anchors.iter().all(|&(light, expected)| {
                    let point = orient(coordinates[&light]);
                    (point.0 + offset.0, point.1 + offset.1) == expected
                });

                if matches {
                    let point = orient(coordinates[&target]);
                    return (point.0 + offset.0, point.1 + offset.1);
                }
            }
        }
    }

    panic!("No se encontró una orientación válida");
}

fn part2(input: &str) -> (i64, i64) {
    locate_light(input, &[(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
}

fn main() {
    let input = fs::read_to_string("inputs/day06.txt").expect("No se pudo leer inputs/day06.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {},{}", answer2.0, answer2.1);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn parse_undirected_connections() {
        let connections = parse("1-2,3\n2-4\n");

        assert_eq!(connections[&1], HashSet::from([2, 3]));
        assert_eq!(connections[&2], HashSet::from([1, 4]));
        assert!(connections[&3].contains(&1));
        assert!(connections[&4].contains(&2));
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn example_part2() {
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

        assert_eq!(locate_light(EXAMPLE, &anchors, 7), (12, 22));
    }
}
