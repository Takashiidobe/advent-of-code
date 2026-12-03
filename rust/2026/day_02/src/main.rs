use std::collections::HashSet;

const EXAMPLE: &str = include_str!("example.txt");
const INPUT: &str = include_str!("input.txt");

fn parse(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

fn part_1(input: &[char]) -> usize {
    let pat = "roygbv";
    let mut prev = 0;
    let mut res = 0;
    for c in input {
        let curr = pat.find(*c).unwrap();
        if prev >= curr {
            res += 6 - (prev - curr);
        } else {
            res += curr - prev;
        }
        prev = curr;
    }
    res
}

fn part_2(input: &[char]) -> usize {
    let colors: HashSet<&char> = HashSet::from_iter(input);
    let deduction = "oygbv"
        .chars()
        .position(|c| colors.contains(&c))
        .map_or(0, |i| 5 - i);

    6 * input.len() - deduction
}

fn main() {
    let example = parse(EXAMPLE);
    let input = parse(INPUT);

    println!("Part 1 Example: {}", part_1(&example));
    println!("Part 1: {}", part_1(&input));
    println!("Part 2 Example: {}", part_2(&example));
    println!("Part 2: {}", part_2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_test() {
        assert_eq!(parse(EXAMPLE), vec![]);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&parse(EXAMPLE)), 11);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&parse(EXAMPLE)), 193050);
    }
}
