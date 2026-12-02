use std::{fs, iter::repeat};

fn waypoint_to_pos(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        // Don't care... input will always be valid
        _ => panic!("Invalid!"),
    }
}

fn part1(input: &str) -> u32 {
    // r will be our start
    let mut curr_pos = 'r';

    input.trim().chars().fold(0, |mut acc, c| {
        let start = waypoint_to_pos(curr_pos);
        let next = waypoint_to_pos(c);
        if start < next {
            acc += next - start
        } else {
            acc += (waypoint_to_pos('v') - start) + next + 1
        }

        curr_pos = c;
        acc
    })
}

fn part2(input: &str) -> u32 {
    // Count frequencies of what we have
    // take from the largest frequency
    // Rearrange the input
    let r_str = input.chars().filter(|c| *c == 'r').collect::<String>();
    let v_str = input.chars().filter(|c| *c == 'v').collect::<String>();
    let b_str = input.chars().filter(|c| *c == 'b').collect::<String>();
    let g_str = input.chars().filter(|c| *c == 'g').collect::<String>();
    let y_str = input.chars().filter(|c| *c == 'y').collect::<String>();
    let o_str = input.chars().filter(|c| *c == 'o').collect::<String>();
    let lol = format!("{r_str}{v_str}{b_str}{g_str}{y_str}{o_str}");
    part1(&lol)
}

fn main() {
    let path = "inputs/day02.txt";
    let input =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("Could not read file {}: {}", path, e));
    println!("{:}", part1(&input));
    println!("{:}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = "roygbv";
        assert_eq!(part1(input), 11);
    }

    #[test]
    fn test_part1_2() {
        let input = "vbgyor";
        assert_eq!(part1(input), 30);
    }

    #[test]
    fn test_part1_3() {
        let input = "vvvvvv";
        assert_eq!(part1(input), 35);
    }

    #[test]
    fn test_part2_1() {
        let input = "rybryb";
        assert_eq!(part1(input), 32);
    }

    // #[test]
    // fn test_part2() {
    //     let input = "57
    //         57
    //         55
    //         57
    //         76
    //         78
    //         57
    //         45
    //         43
    //         78
    //         43
    //         76
    //         43
    //         78
    //         57
    //         45
    //         57
    //         76
    //         43
    //         43
    //         76";
    //
    //     assert_eq!(part2(input), 193050);
    // }
}
