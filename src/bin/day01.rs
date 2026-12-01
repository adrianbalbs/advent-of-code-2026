use std::fs;

fn part1(input: &str) {
    todo!();
}

fn part2(input: &str) {
    todo!();
}

fn main() {
    let path = "inputs/day01.txt";
    let input =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("Could not read file {}: {}", path, e));
    println!("{:?}", input);
}
