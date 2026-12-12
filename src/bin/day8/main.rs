fn parse(input: &str) -> (String, usize, usize) {
    let mut lines = input.lines();
    let mut field = |label: &str| {
        lines
            .next()
            .and_then(|line| line.strip_prefix(label))
            .unwrap_or_else(|| panic!("expected a line starting with {label:?}"))
            .trim()
    };

    let seed = field("Seed:");
    let start = field("Password start:").parse().unwrap();
    let length = field("Password length:").parse().unwrap();

    (seed.to_string(), start, length)
}

fn part1_naive(seed: &str, start: usize, length: usize) -> String {
    let mut extended_seed = seed.to_string();

    let mut turn = 0;
    while extended_seed.len() < start + length {
        let extension: String = extended_seed.chars().skip(turn).take(turn + 1).collect();
        extended_seed.push_str(&extension.chars().rev().collect::<String>());
        turn += 1
    }

    extended_seed.chars().skip(start - 1).take(length).collect()
}

fn part1_as_part2(seed: &str, start: usize, length: usize) -> String {
    part2_inner(seed, start as u128, length)
}

fn part2(seed: &str, start: usize, length: usize) -> String {
    let start = 100_000_000_000_000 + start as u128;
    part2_inner(seed, start, length)
}

fn part2_inner(seed: &str, start: u128, length: usize) -> String {
    let seed: Vec<char> = seed.chars().collect();
    let seed_len = seed.len() as u128;

    (start..start + length as u128)
        .map(|mut position| {
            while position > seed_len {
                let extension_index = position - seed_len - 1;

                let turn = (8 * extension_index + 1).isqrt().div_ceil(2);
                let block_start = turn * (turn - 1) / 2;
                let offset = extension_index - block_start;

                position = 2 * turn - 1 - offset;
            }
            seed[position as usize - 1]
        })
        .collect()
}

fn main() {
    let (seed, start, length) = parse(include_str!("input-real"));
    println!(
        "Part 1 (Naive Method): {}",
        part1_naive(&seed, start, length)
    );
    println!(
        "Part 1 (Using Part 2): {}",
        part1_as_part2(&seed, start, length)
    );
    println!("Part 2: {}", part2(&seed, start, length));
}
