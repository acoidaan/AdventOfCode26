use std::fs;

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn part1(input: &str) -> usize {
    let grid = parse(input);

    let rows = grid.len();
    let columns = grid[0].len();

    let mut total = 0;
    for row in 0..rows {
        for column in 0..columns {
            if grid[row][column] != '#' {
                continue;
            }
            let remaining_rows = rows - row - 1;
            let remaining_columns = columns - column - 1;

            let max_size = remaining_rows.min(remaining_columns);

            for size in 1..=max_size {
                if grid[row][column + size] == '#'
                    && grid[row + size][column] == '#'
                    && grid[row + size][column + size] == '#'
                {
                    total += 1;
                }
            }
        }
    }
    total
}

fn part2(input: &str) -> usize {
    let grid = parse(input);

    let rows = grid.len();
    let columns = grid[0].len();

    let mut trees: Vec<(isize, isize)> = Vec::new();

    for (row, line) in grid.iter().enumerate() {
        for (column, &cell) in line.iter().enumerate() {
            if cell != '#' {
                continue;
            }

            trees.push((row as isize, column as isize));
        }
    }

    let mut total = 0;

    for &(row_a, column_a) in &trees {
        for &(row_b, column_b) in &trees {
            if row_a == row_b && column_a == column_b {
                continue;
            }

            let dr = row_b - row_a;
            let dc = column_b - column_a;

            let row_c = row_b - dc;
            let column_c = column_b + dr;

            let row_d = row_a - dc;
            let column_d = column_a + dr;

            if row_c < 0
                || row_c >= rows as isize
                || column_c < 0
                || column_c >= columns as isize
                || row_d < 0
                || row_d >= rows as isize
                || column_d < 0
                || column_d >= columns as isize
            {
                continue;
            }

            if grid[row_c as usize][column_c as usize] == '#'
                && grid[row_d as usize][column_d as usize] == '#'
            {
                total += 1;
            }
        }
    }

    total / 4
}

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").expect("No se pudo leer inputs/day03.txt");

    let answer1 = part1(&input);
    let answer2 = part2(&input);

    println!("Parte 1: {answer1}");
    println!("Parte 2: {answer2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_grid() {
        let grid = parse("#..\n.##\n");

        assert_eq!(grid, vec![vec!['#', '.', '.'], vec!['.', '#', '#']]);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1("#.#\n...\n#.#"), 1);
    }

    #[test]
    fn full_5_5_grid_of_trees() {
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
    }

    #[test]
    fn full_7_7_grid_of_trees() {
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        )
    }
}
