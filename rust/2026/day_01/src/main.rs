use std::collections::HashMap;

const EXAMPLE: &str = include_str!("example.txt");
const INPUT: &str = include_str!("input.txt");

fn parse(input: &str) -> Vec<i32> {
    input.lines().map(|f| f.parse().unwrap()).collect()
}

fn part_1(input: &[i32]) -> i32 {
    let mut m: HashMap<i32, i32> = HashMap::new();
    for num in input {
        *m.entry(*num).or_default() += 1;
    }

    let mut items: Vec<_> = m.into_iter().collect();
    items.sort_by_key(|a| std::cmp::Reverse(a.1));
    let top_three: Vec<i32> = items.into_iter().take(3).map(|(a, _)| a).collect();

    top_three.into_iter().product()
}

fn part_2(input: &[i32]) -> i32 {
    let mut m: HashMap<i32, i32> = HashMap::new();
    for num in input {
        *m.entry(*num).or_default() += 1;
    }

    let mut items: Vec<_> = m.into_iter().collect();
    items.sort_by_key(|a| a.1);
    let top_three: Vec<i32> = items.into_iter().take(3).map(|(a, _)| a).collect();

    top_three.into_iter().product()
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
        assert_eq!(parse(EXAMPLE), vec![57]);
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&parse(EXAMPLE)), 193050);
    }
}
