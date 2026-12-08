use itertools::Itertools;
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(self, current: usize) -> usize {
        match self {
            Button::Append(n) => current * 10 + n,
            Button::Multiply(n) => current * n,
            Button::Divide(n) => current / n,
            Button::Replace(m, n) => current
                .to_string()
                .replace(&m.to_string(), &n.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", current).parse::<usize>().unwrap(),
            Button::Backspace => current / 10,
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| {
            let label = token
                .strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .unwrap_or_else(|| panic!("button not in brackets: {token}"));
            parse_button(label)
        })
        .collect_vec()
}

fn parse_button(label: &str) -> Button {
    match label {
        "bksp" => Button::Backspace,
        "oct" => Button::Octal,
        _ => {
            if let Some(n) = label.strip_prefix('*') {
                Button::Multiply(digit(n))
            } else if let Some(n) = label.strip_prefix('/') {
                Button::Divide(digit(n))
            } else if let Some((from, to)) = label.split_once("->") {
                Button::Replace(digit(from), digit(to))
            } else {
                Button::Append(digit(label))
            }
        }
    }
}

fn digit(s: &str) -> usize {
    match s.as_bytes() {
        [d @ b'0'..=b'9'] => (d - b'0') as usize,
        _ => panic!("expected a single digit, got: {s}"),
    }
}

fn neighbors(current: usize, buttons: &[Button]) -> impl Iterator<Item = usize> + '_ {
    buttons.iter().map(move |b| b.apply(current))
}

fn part1(input: &[Button]) -> usize {
    let mut visited = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..3 {
        frontier = frontier
            .iter()
            .flat_map(|&current| neighbors(current, input))
            .filter(|&next| visited.insert(next))
            .collect();
    }

    visited.iter().sum()
}

fn part2(input: &[Button]) -> usize {
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);

    while let Some(current) = queue.pop_front() {
        for next in neighbors(current, input).filter(|&next| next <= 9999) {
            if visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    visited.iter().sum()
}

fn main() {
    let parsed = parse(include_str!("input-real"));

    let part1 = part1(&parsed);
    let part2 = part2(&parsed);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}

#[cfg(test)]
mod tests {
    use crate::{parse, part1, part2};

    #[test]
    fn test_examples() {
        assert_eq!(4268, part1(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]")));
        assert_eq!(35332647, part2(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]")));
    }
}
