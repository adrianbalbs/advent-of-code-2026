use std::{collections::HashMap, fs};

fn distribute_into_buckets(input: &str) -> Vec<Vec<&str>> {
    let id_freqs = input
        .lines()
        .map(str::trim)
        .fold(HashMap::new(), |mut map, e| {
            map.entry(e).and_modify(|v| *v += 1).or_insert(1);
            map
        });

    // Bucket the ids by frequency
    let max_freq = id_freqs.values().copied().max().unwrap_or(0);
    id_freqs
        .iter()
        .fold(vec![vec![]; max_freq + 1], |mut acc, (k, v)| {
            acc[*v].push(*k);
            acc
        })
}

fn part1(input: &str) -> i32 {
    // ids will be ordered by frequency so we can just grab top 3 from end of list
    distribute_into_buckets(input)
        .iter()
        .flatten()
        .rev()
        .take(3)
        .map(|v| v.parse::<i32>().unwrap())
        .product()
}

fn part2(input: &str) -> i32 {
    // basically same as part 1 but take the first 3 elements
    distribute_into_buckets(input)
        .iter()
        .flatten()
        .take(3)
        .map(|v| v.parse::<i32>().unwrap())
        .product()
}

fn main() {
    let path = "inputs/day01.txt";
    let input =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("Could not read file {}: {}", path, e));
    println!("{:}", part1(&input));
    println!("{:}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "57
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
            76";

        assert_eq!(part1(input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = "57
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
            76";

        assert_eq!(part2(input), 193050);
    }
}
