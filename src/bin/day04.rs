use std::fs;

fn part1(input: &str) -> u32 {
    0
}

fn part2(input: &str) -> u32 {
    0
}

fn main() {
    let path = "inputs/day04.txt";
    let input =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("Could not read file {}: {}", path, e));
    println!("{:}", part1(&input));
    println!("{:}", part2(&input));
}
