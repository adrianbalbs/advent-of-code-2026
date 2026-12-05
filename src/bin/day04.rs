use std::fs;

fn has_valid_pattern_for_len(barcode: &[char], pattern_len: usize) -> bool {
    let mut pattern: Vec<Option<char>> = vec![None; pattern_len];
    for (index, ch) in barcode.iter().enumerate() {
        // ? can be anything, so we skip this
        if *ch == '?' {
            continue;
        }
        // Iterating for substrings is a pain, we can probably 'hash' the index using modulo
        if let Some(sub_ch) = pattern[index % pattern_len]
            && sub_ch != *ch
        {
            return false;
        }
        // If there's a char that isn't '?' then it must appear in the pattern
        pattern[index % pattern_len] = Some(*ch);
    }

    true
}

fn part1(input: &str) -> u32 {
    let barcodes = input
        .trim()
        .lines()
        .map(|barcode| barcode.trim().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    barcodes
        .iter()
        .filter_map(|b| (1..=b.len()).find(|&n| has_valid_pattern_for_len(b, n)))
        .map(|n| n as u32)
        .sum()
}

fn part2(input: &str) -> u32 {
    let barcode = input
        .trim()
        .lines()
        .flat_map(|barcode| barcode.trim().chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    (1..=barcode.len())
        .find(|&n| has_valid_pattern_for_len(&barcode, n))
        .unwrap_or_default() as u32
}

fn main() {
    let path = "inputs/day04.txt";
    let input =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("Could not read file {}: {}", path, e));
    println!("{:}", part1(&input));
    println!("{:}", part2(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_ex1() {
        let input = "\
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???";
        assert_eq!(part1(input), 16);
    }
}
