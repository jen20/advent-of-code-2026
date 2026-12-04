use itertools::Itertools;
use std::iter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Red,
}

impl Waypoint {
    fn steps_to(self, to: Waypoint) -> usize {
        const RING_SIZE: usize = 6;
        (to as usize + RING_SIZE - 1 - self as usize) % RING_SIZE + 1
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!("unexpected input"),
        }
    }
}

fn parse(program: &str) -> Vec<Waypoint> {
    program.chars().map(Waypoint::from).collect::<Vec<_>>()
}

fn part1(program: &[Waypoint]) -> usize {
    iter::once(&Waypoint::Red)
        .chain(program.iter())
        .copied()
        .tuple_windows::<(Waypoint, Waypoint)>()
        .map(|(from, to)| from.steps_to(to))
        .sum()
}

fn part2(program: &[Waypoint]) -> usize {
    let mut program = program.to_vec();
    program.sort_unstable_by(|a, b| b.cmp(a));
    part1(&program)
}

fn main() {
    let input = parse(include_str!("input-real"));
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_examples_part1() {
        assert_eq!(11, super::part1(&super::parse("roygbv")));
        assert_eq!(30, super::part1(&super::parse("vbgyor")));
        assert_eq!(35, super::part1(&super::parse("vvvvvv")));
        assert_eq!(18, super::part1(&super::parse("rrr")));
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!(33, super::part2(&super::parse("vrvbvg")));
        assert_eq!(55, super::part2(&super::parse("groovyyoyo")));
        assert_eq!(103, super::part2(&super::parse("roygbvroygbvroygbv")));
    }
}
