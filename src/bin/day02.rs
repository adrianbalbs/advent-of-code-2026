use std::fs;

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
    // Cluster the waypoints together in the order of rvbgyo which gives the optimal distance
    let [r_str, v_str, b_str, g_str, y_str, o_str] = ['r', 'v', 'b', 'g', 'y', 'o']
        .map(|ch| input.chars().filter(|&c| c == ch).collect::<String>());
    part1(&format!("{r_str}{v_str}{b_str}{g_str}{y_str}{o_str}"))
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
        assert_eq!(part2(input), 32);
    }

    #[test]
    fn test_part2_2() {
        let input = "groovyyoyo";
        assert_eq!(part2(input), 55);
    }

    #[test]
    fn test_part2_3() {
        let input = "roygbvroygbvroygbv";
        assert_eq!(part2(input), 103);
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
