use itertools::Itertools;

fn single_barcode_len(barcode: &str) -> usize {
    let chars = barcode.chars().collect_vec();
    (1..=chars.len())
        .find(|&len| {
            (0..len).all(|i| {
                chars[i..]
                    .iter()
                    .step_by(len)
                    .filter(|&&c| c != '?')
                    .all_equal()
            })
        })
        .unwrap_or(0)
}

fn part1(input: &str) -> usize {
    input.lines().map(single_barcode_len).sum()
}

fn part2(input: &str) -> usize {
    single_barcode_len(&input.lines().collect::<String>())
}

fn main() {
    let input = include_str!("input-real");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::single_barcode_len;
    #[test]
    fn test_examples() {
        assert_eq!(3, single_barcode_len("rgbrgbrgbr"));
        assert_eq!(1, single_barcode_len("???"));
        assert_eq!(5, single_barcode_len("o??v???y"));
    }
}
