use std::fs;

fn minimum_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    let length = bytes.len();

    for pattern_length in 1..=length {
        let mut slots: Vec<Option<u8>> = vec![None; pattern_length];
        let mut valid = true;

        for (position, &color) in bytes.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = position % pattern_length;

            match slots[slot] {
                None => {
                    slots[slot] = Some(color);
                }
                Some(existing_color) if existing_color != color => {
                    valid = false;
                    break;
                }
                _ => {}
            }
        }

        if valid {
            return pattern_length;
        }
    }

    unreachable!("Siempre debería existir un patrón válido");
}

fn part1(input: &str) -> usize {
    let mut total = 0;

    for barcode in input.lines() {
        total += minimum_instructions(barcode);
    }

    total
}

fn part2(input: &str) -> usize {
    let barcode: String = input.lines().collect();

    minimum_instructions(&barcode)
}

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").expect("No se pudo leer inputs/day04.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const EXAMPLE_PART2: &str = concat!(
        "rro??\n",
        "?g\n",
        "?g???\n",
        "??r?????\n",
        "??g?\n",
        "??\n",
        "yy?v?o\n",
        "???v\n",
        "b?g??\n",
        "?y??v?or\n",
        "????r?o\n",
        "??\n",
        "?????\n",
        "?r??v?r\n",
    );

    #[test]
    fn minimum_instructions_for_each_barcode() {
        assert_eq!(minimum_instructions("rgbrgbrgbr"), 3);
        assert_eq!(minimum_instructions("?rv"), 2);
        assert_eq!(minimum_instructions("o??v???y"), 5);
        assert_eq!(minimum_instructions("??bg?v??"), 4);
        assert_eq!(minimum_instructions("??b?????"), 1);
        assert_eq!(minimum_instructions("???"), 1);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE_PART2), 16);
    }
}
