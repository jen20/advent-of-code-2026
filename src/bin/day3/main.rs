use itertools::Itertools;
use std::collections::{BTreeSet, HashSet};

fn parse<S>(input: &str) -> S
where
    S: FromIterator<(i64, i64)>,
{
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(col, cell)| (cell == '#').then_some((row as i64, col as i64)))
        })
        .collect()
}

fn part1(points: &BTreeSet<(i64, i64)>) -> usize {
    points
        .iter()
        .chunk_by(|(row, _)| row)
        .into_iter()
        .map(|(row, rpoints)| {
            rpoints
                .map(|&(_, col)| col)
                .array_combinations::<2>()
                .filter(|[c1, c2]| {
                    let bottom = row + (c2 - c1);
                    points.contains(&(bottom, *c1)) && points.contains(&(bottom, *c2))
                })
                .count()
        })
        .sum()
}

fn part2(points: &HashSet<(i64, i64)>) -> usize {
    let points_making_squares = points
        .iter()
        .array_combinations::<2>()
        .map(|[&(r1, c1), &(r2, c2)]| {
            let delta_row = r2 - r1;
            let delta_col = c2 - c1;
            let clockwise = (-delta_col, delta_row);
            let anticlockwise = (delta_col, -delta_row);

            [clockwise, anticlockwise]
                .into_iter()
                .filter(|&(offset_rows, offset_cols)| {
                    points.contains(&(r1 + offset_rows, c1 + offset_cols))
                        && points.contains(&(r2 + offset_rows, c2 + offset_cols))
                })
                .count()
        })
        .sum::<usize>();

    points_making_squares / 4
}

fn main() {
    let input = include_str!("input-real");

    println!("Part 1: {:?}", part1(&parse(input)));
    println!("Part 2: {:?}", part2(&parse(input)));
}

#[cfg(test)]
mod tests {
    use crate::{parse, part1, part2};

    #[test]
    fn test_examples_part1() {
        assert_eq!(2, part1(&parse(include_str!("input-sample-1"))));
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!(5, part2(&parse(include_str!("input-sample-4"))));
    }
}
