use std::fs;

struct Input {
    seed: Vec<u8>,
    password_start: u128,
    password_length: usize,
}

fn parse(input: &str) -> Input {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .and_then(|line| line.strip_prefix("Seed: "))
        .expect("Falta la semilla")
        .as_bytes()
        .to_vec();
    let password_start = lines
        .next()
        .and_then(|line| line.strip_prefix("Password start: "))
        .expect("Falta el inicio de la contraseña")
        .parse()
        .expect("Inicio de contraseña no válido");
    let password_length = lines
        .next()
        .and_then(|line| line.strip_prefix("Password length: "))
        .expect("Falta la longitud de la contraseña")
        .parse()
        .expect("Longitud de contraseña no válida");

    Input {
        seed,
        password_start,
        password_length,
    }
}

fn generated_length(seed_length: u128, step: u128) -> u128 {
    seed_length + step * (step + 1) / 2
}

fn character_at(seed: &[u8], mut position: u128) -> u8 {
    let seed_length = seed.len() as u128;

    while position > seed_length {
        let mut low = 1;
        let mut high = 1;

        while generated_length(seed_length, high) < position {
            high *= 2;
        }

        while low < high {
            let middle = (low + high) / 2;
            if generated_length(seed_length, middle) >= position {
                high = middle;
            } else {
                low = middle + 1;
            }
        }

        let step = low;
        let previous_length = generated_length(seed_length, step - 1);
        let offset_in_append = position - previous_length;
        position = 2 * step - offset_in_append;
    }

    seed[(position - 1) as usize]
}

fn password_at(seed: &[u8], start: u128, length: usize) -> String {
    (0..length)
        .map(|offset| character_at(seed, start + offset as u128) as char)
        .collect()
}

fn part1(input: &str) -> String {
    let input = parse(input);
    password_at(&input.seed, input.password_start, input.password_length)
}

fn part2(input: &str) -> String {
    const START_OFFSET: u128 = 100_000_000_000_000;

    let input = parse(input);
    password_at(
        &input.seed,
        input.password_start + START_OFFSET,
        input.password_length,
    )
}

fn main() {
    let input = fs::read_to_string("inputs/day08.txt").expect("No se pudo leer inputs/day08.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn parse_input() {
        let input = parse(EXAMPLE);

        assert_eq!(input.seed, b"abcde");
        assert_eq!(input.password_start, 60);
        assert_eq!(input.password_length, 8);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
