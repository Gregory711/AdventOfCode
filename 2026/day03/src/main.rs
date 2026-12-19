use std::cmp;

fn print_tree_square_count(input: &String) {
    let mut grid: Vec<Vec<char>> = vec![];

    for line in input.lines() {
        grid.push(line.chars().collect());
    }

    let mut square_count: usize = 0;

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            // determine how many possible squares there are to evaluate
            let remaining_rows: usize = grid.len() - row - 1;
            let remaining_cols: usize = grid[row].len() - col - 1;
            let remaining_squares: usize = cmp::min(remaining_rows, remaining_cols);

            // evaluate the possible squares and increment when matches are found
            // just check all four squares are trees
            for i in 1..=remaining_squares {
                if grid[row][col] == '#'
                    && grid[row][col+i] == '#'
                    && grid[row+i][col] == '#' 
                    && grid[row+i][col+i] == '#' {
                    //println!("Square at ({},{}) with size {}", row, col, i);
                    square_count += 1;
                }
            }
        }
    }

    println!("{}", square_count);
}

fn main() {
    //for &file in &["test3.txt"] {
    for &file in &["test1.txt", "test2.txt", "test3.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day03/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("Part 1: {}:", file);
        print_tree_square_count(&input);
    }
}
