use std::collections::HashSet;

const EXAMPLE: &str = include_str!("example.txt");
const INPUT: &str = include_str!("input.txt");

fn parse(input: &str) -> HashSet<(i64, i64)> {
    let mut set = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                set.insert((y as i64, x as i64));
            }
        }
    }
    set
}

fn part_1(trees: &HashSet<(i64, i64)>) -> usize {
    let mut count = 0;
    for &(y1, x1) in trees {
        for &(y2, x2) in trees {
            let side = y2 - y1;
            if side > 0 && x2 - x1 == side && trees.contains(&(y1, x2)) && trees.contains(&(y2, x1))
            {
                count += 1;
            }
        }
    }
    count
}

fn part_2(trees: &HashSet<(i64, i64)>) -> usize {
    let mut count = 0;
    for &(y1, x1) in trees {
        for &(y2, x2) in trees {
            let dy = y2 - y1;
            let dx = x2 - x1;
            if (dy != 0 || dx != 0)
                && trees.contains(&(y1 - dx, x1 + dy))
                && trees.contains(&(y2 - dx, x2 + dy))
            {
                count += 1;
            }
        }
    }
    count / 4
}

fn main() {
    println!("Part 1 Example: {}", part_1(&parse(EXAMPLE)));
    println!("Part 1: {}", part_1(&parse(INPUT)));
    println!("Part 2 Example: {}", part_2(&parse(EXAMPLE)));
    println!("Part 2: {}", part_2(&parse(INPUT)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_test() {
        assert_eq!(parse("#..\n..#"), HashSet::from([(0, 0), (1, 2)]));
    }

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(&parse(EXAMPLE)), 2);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(&parse(EXAMPLE)), 2);
    }
}
