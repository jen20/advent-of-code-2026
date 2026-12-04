use itertools::Itertools;
use std::collections::HashMap;

const REAL_INPUT: &str = include_str!("input-real");

fn parse(input: &str) -> HashMap<u64, usize> {
    input
        .lines()
        .map(|x| x.parse::<u64>().expect("u64 as input"))
        .counts()
}

fn part1(counts: &HashMap<u64, usize>) -> u64 {
    counts
        .iter()
        .k_largest_by(3, |a, b| a.1.cmp(b.1))
        .map(|x| x.0)
        .product::<u64>()
}

fn part2(counts: &HashMap<u64, usize>) -> u64 {
    counts
        .iter()
        .k_smallest_by(3, |a, b| a.1.cmp(b.1))
        .map(|x| x.0)
        .product::<u64>()
}

fn main() {
    let parsed_input = parse(REAL_INPUT);

    println!("Part 1: {}", part1(&parsed_input));
    println!("Part 2: {}", part2(&parsed_input));
}

#[cfg(test)]
mod tests {
    const SAMPLE_INPUT: &str = include_str!("input-sample");

    #[test]
    fn test_sample() {
        let parsed_input = super::parse(SAMPLE_INPUT);

        assert_eq!(super::part1(&parsed_input), 186276);
        assert_eq!(super::part2(&parsed_input), 193050);
    }
}
