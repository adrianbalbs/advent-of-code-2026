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
                let top_left = col;
                let top_right = col + i;
                let bot_left = row + i;
                if grid[row][top_left] == '#'
                    && grid[row][top_right] == '#'
                    && grid[bot_left][col] == '#'
                    && grid[bot_left][top_right] == '#'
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
                let top_left = col;
                let top_right = col + i;
                let bot_left = row + i;

                for rotation in 0..top_right - top_left {
                    if grid[row][top_left + rotation] == '#'
                        && grid[row + rotation][top_right] == '#'
                        && grid[bot_left - rotation][col] == '#'
                        && grid[bot_left][top_right - rotation] == '#'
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
