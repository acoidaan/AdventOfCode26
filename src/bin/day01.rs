use std::collections::HashMap;
use std::fs;

fn parse(input: &str) -> Vec<u64> {
    let mut ids = Vec::new();

    for line in input.lines() {
        let id = line.parse::<u64>().expect("El ID deberia ser un numero");
        ids.push(id);
    }

    ids
}

fn count_ids(ids: &[u64]) -> HashMap<u64, usize> {
    let mut counts = HashMap::new();

    for &id in ids {
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    counts
}

fn part1(input: &str) -> u64 {
    let ids = parse(input);
    let counts = count_ids(&ids);

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|item| std::cmp::Reverse(item.1));

    ranked.iter().take(3).map(|(id, _count)| *id).product()
}

fn part2(input: &str) -> u64 {
    let ids = parse(input);
    let counts = count_ids(&ids);

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|item| item.1);

    ranked.iter().take(3).map(|(id, _count)| *id).product()
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("No se pudo leer inputs/day01.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn parse_ids() {
        assert_eq!(parse("57\n55\n76\n"), vec![57, 55, 76]);
    }

    #[test]
    fn count_repeated_ids() {
        let counts = count_ids(&[57, 57, 55, 57]);

        assert_eq!(counts.get(&57), Some(&3));
        assert_eq!(counts.get(&55), Some(&1));
    }
    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
