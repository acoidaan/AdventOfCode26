use std::fs;

fn color_position(color: char) -> u64 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Color desconocido: {color}"),
    }
}

fn part1(input: &str) -> u64 {
    let mut current = 0;
    let mut total = 0;

    for instruction in input.trim().chars() {
        let target = color_position(instruction);
        let mut distance = (target + 6 - current) % 6;

        if distance == 0 {
            distance = 6;
        }

        total += distance;
        current = target;
    }

    total
}

fn part2(input: &str) -> u64 {
    let mut remaining = [0_u64; 6];

    for instruction in input.trim().chars() {
        let position = color_position(instruction);
        remaining[position as usize] += 1;
    }

    let mut current = 0;
    let mut total = 0;
    while remaining.iter().any(|&count| count > 0) {
        let mut best_target = None;
        let mut best_distance = 0;

        for target in 0..6 {
            if remaining[target as usize] == 0 {
                continue;
            }

            let mut distance = (target + 6 - current) % 6;

            if distance == 0 {
                distance = 6;
            }

            if distance > best_distance {
                best_distance = distance;
                best_target = Some(target);
            }
        }

        let target = best_target.expect("Deberia quedar alguna instruccion");

        remaining[target as usize] -= 1;
        total += best_distance;
        current = target;
    }

    total
}

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").expect("No se pudo leer inputs/day02.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn color_positions() {
        assert_eq!(color_position('r'), 0);
        assert_eq!(color_position('o'), 1);
        assert_eq!(color_position('y'), 2);
        assert_eq!(color_position('g'), 3);
        assert_eq!(color_position('b'), 4);
        assert_eq!(color_position('v'), 5);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
