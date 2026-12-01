use std::{collections::HashMap, fs};

fn part1(input: &str) -> i32 {
    let id_freqs = input
        .lines()
        .map(str::trim)
        .fold(HashMap::new(), |mut map, e| {
            map.entry(e).and_modify(|v| *v += 1).or_insert(1);
            map
        });
    let max_freq = id_freqs.values().copied().max().unwrap_or(0);

    let buckets = id_freqs
        .iter()
        .fold(vec![vec![]; max_freq + 1], |mut acc, (k, v)| {
            acc[*v].push(*k);
            acc
        });

    let mut top_three: Vec<&str> = vec![];
    for bucket in buckets.iter().rev() {
        for item in bucket {
            top_three.push(*item);
            if top_three.len() == 3 {
                return top_three
                    .iter()
                    .map(|v| v.parse::<i32>().unwrap())
                    .product();
            }
        }
    }

    0
}

fn part2(input: &str) -> i32 {
    let id_freqs = input
        .lines()
        .map(str::trim)
        .fold(HashMap::new(), |mut map, e| {
            map.entry(e).and_modify(|v| *v += 1).or_insert(1);
            map
        });
    let max_freq = id_freqs.values().copied().max().unwrap_or(0);

    let buckets = id_freqs
        .iter()
        .fold(vec![vec![]; max_freq + 1], |mut acc, (k, v)| {
            acc[*v].push(*k);
            acc
        });

    let mut bot_three: Vec<&str> = vec![];
    for bucket in buckets.iter() {
        for item in bucket {
            bot_three.push(*item);
            if bot_three.len() == 3 {
                return bot_three
                    .iter()
                    .map(|v| v.parse::<i32>().unwrap())
                    .product();
            }
        }
    }

    0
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
