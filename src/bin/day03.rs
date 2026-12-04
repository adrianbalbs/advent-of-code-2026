use std::{cmp, fs};

fn part1(input: &str) -> u32 {
    let grid = input
        .trim()
        .lines()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();
    let row_size = grid.len();
    let col_size = grid[0].len();

    let mut squares = 0;

    // Classic O(n^3) brute force
    for (row, cols) in grid.iter().enumerate() {
        for (col, val) in cols.iter().enumerate() {
            if *val == '.' {
                continue;
            }
            for i in 1..cmp::min(row_size - row, col_size - col) {
                let col_dx = col + i;
                let row_dy = row + i;
                if grid[row][col] == '#'
                    && grid[row][col_dx] == '#'
                    && grid[row_dy][col] == '#'
                    && grid[row_dy][col_dx] == '#'
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2(input: &str) -> u32 {
    let grid = input
        .trim()
        .lines()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();
    let row_size = grid.len();
    let col_size = grid[0].len();

    let mut squares = 0;

    // Holy brute force
    for (row, cols) in grid.iter().enumerate() {
        for (col, _) in cols.iter().enumerate() {
            for i in 1..cmp::min(row_size - row, col_size - col) {
                let col_dx = col + i;
                let row_dy = row + i;

                // When the top left corner gets to where the right corner used to
                // be, stop the loop
                for rotation in 0..col_dx - col {
                    if grid[row][col + rotation] == '#'
                        && grid[row + rotation][col_dx] == '#'
                        && grid[row_dy - rotation][col] == '#'
                        && grid[row_dy][col_dx - rotation] == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

fn main() {
    let path = "inputs/day03.txt";
    let input =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("Could not read file {}: {}", path, e));
    println!("{:}", part1(&input));
    println!("{:}", part2(&input));
}
