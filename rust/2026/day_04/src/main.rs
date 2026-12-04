#![allow(dead_code)]

const EXAMPLE: &str = include_str!("example.txt");
const INPUT: &str = include_str!("input.txt");

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

fn dfs(barcode: &[char]) -> usize {
    for length in 1..=barcode.len() {
        let mut instructions = vec!['?'; length];
        let mut valid = true;

        for (i, &color) in barcode.iter().enumerate() {
            if color == '?' {
                continue;
            }

            let slot = &mut instructions[i % length];
            if *slot != '?' && *slot != color {
                valid = false;
                break;
            }
            *slot = color;
        }

        if valid {
            return length;
        }
    }
    // empty case
    0
}

fn part_1(input: &[Vec<char>]) -> usize {
    input.iter().map(|barcode| dfs(barcode)).sum()
}

fn part_2(input: &[Vec<char>]) -> usize {
    let barcode: Vec<char> = input.iter().flatten().copied().collect();
    dfs(&barcode)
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
    fn example() {
        assert_eq!(part_1(&parse(EXAMPLE)), 16);
        assert_eq!(part_2(&parse(EXAMPLE)), 16);
    }
}
