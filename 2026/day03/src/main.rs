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

fn is_tree(grid: &Vec<Vec<char>>, loc: (usize, usize)) -> bool {
    return grid[loc.0][loc.1] == '#';
}

fn all_trees(grid: &Vec<Vec<char>>, top_left: (usize, usize),
    top_right: (usize, usize), bottom_left: (usize, usize),
    bottom_right: (usize, usize)) -> bool {
    return is_tree(grid, top_left) && is_tree(grid, top_right)
        && is_tree(grid, bottom_left) && is_tree(grid, bottom_right);
}

fn print_rotated_tree_square_count(input: &String) {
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
            let remaining_sizes: usize = cmp::min(remaining_rows, remaining_cols);

            // evaluate every possible rotation of square with given size and origin by
            // iterating through the rotations until cycled back to starting square
            // each time just check the four corners and if they are all trees increment
            for i in 1..=remaining_sizes {
                // calculate the starting square corners
                let top_left: (usize, usize) = (row, col);
                let top_right: (usize, usize) = (row, col+i);
                let bottom_left: (usize, usize) = (row+i, col);
                let bottom_right: (usize, usize) = (row+i, col+i);

                let mut a: (usize, usize) = top_left;
                let mut b: (usize, usize) = top_right;
                let mut c: (usize, usize) = bottom_left;
                let mut d: (usize, usize) = bottom_right;

                // rotate the square until reach a full 360 back to starting square
                for _ in 0..i {
                    if all_trees(&grid, a, b, c, d) {
                        square_count += 1;
                    }
                    a.1 += 1; // to the right
                    b.0 += 1; // down
                    c.0 -= 1; // up
                    d.1 -= 1; // to the left
                }
            }
        }
    }
    println!("{}", square_count);
}

fn main() {
    //for &file in &["test3.txt"] {
    for &file in &["test1.txt", "test2.txt", "test3.txt", "test4.txt", "input.txt"] {
        let input = std::fs::read_to_string(format!("day03/{}", file))
            .expect(&format!("Failed to read file: {}", file))
            .trim_end()
            .to_string();

        println!("Part 1: {}:", file);
        print_tree_square_count(&input);
        println!("Part 2: {}:", file);
        print_rotated_tree_square_count(&input);
    }
}
