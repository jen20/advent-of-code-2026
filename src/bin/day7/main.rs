use num_rational::Ratio;
use std::collections::{BTreeMap, HashMap};

type Point = (isize, isize);

#[derive(Debug)]
enum Instruction<'a> {
    At(Point),
    Offset(&'a str, Point),
    Between(&'a str, &'a str),
}

fn parse_point(s: &str) -> Point {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(input: &str) -> Vec<(String, Instruction<'_>)> {
    input
        .lines()
        .map(|line| {
            let (name, rest) = line.split_once(" is ").unwrap();
            let location = if let Some(point) = rest.strip_prefix("at ") {
                Instruction::At(parse_point(point))
            } else if let Some(names) = rest.strip_prefix("between ") {
                let (a, b) = names.split_once(" and ").unwrap();
                Instruction::Between(a, b)
            } else {
                let (offset, origin) = rest.split_once(" from ").unwrap();
                Instruction::Offset(origin, parse_point(offset))
            };
            (name.to_string(), location)
        })
        .collect()
}

struct Equation {
    terms: BTreeMap<String, Ratio<i128>>,
    rhs: [Ratio<i128>; 2],
}

impl Equation {
    fn from_instruction(name: String, clue: &Instruction) -> Self {
        let mut terms = BTreeMap::<_, Ratio<i128>>::new();
        let (x, y) = match *clue {
            Instruction::At(point) => {
                terms.insert(name, 1.into());
                point
            }
            Instruction::Offset(origin, offset) => {
                terms.insert(name, 1.into());
                *terms.entry(origin.to_string()).or_default() -= 1;
                offset
            }
            Instruction::Between(a, b) => {
                terms.insert(name, 2.into());
                *terms.entry(a.to_string()).or_default() -= 1;
                *terms.entry(b.to_string()).or_default() -= 1;
                (0, 0)
            }
        };
        terms.retain(|_, c| *c != Ratio::<i128>::default());
        Self {
            terms,
            rhs: [x, y].map(|v| Ratio::from_integer(v as i128)),
        }
    }

    fn eliminate(&mut self, name: &str, pivot: &Self) {
        let factor = self.terms[name] / pivot.terms[name];
        for (variable, coefficient) in &pivot.terms {
            *self.terms.entry(variable.clone()).or_default() -= factor * coefficient;
        }
        self.terms.retain(|_, c| *c != Ratio::<i128>::default());
        for (value, pivot_value) in self.rhs.iter_mut().zip(pivot.rhs) {
            *value -= factor * pivot_value;
        }
    }
}

fn locate(instructions: &[(String, Instruction)], target: &str) -> Point {
    let mut pivots = HashMap::new();
    'clues: for (name, clue) in instructions {
        let mut row = Equation::from_instruction(name.clone(), clue);

        while let Some(variable) = row.terms.keys().find(|&v| v != target).cloned() {
            if let Some(pivot) = pivots.get(&variable) {
                row.eliminate(&variable, pivot);
            } else {
                pivots.insert(variable, row);
                continue 'clues;
            }
        }
        if let Some(&coefficient) = row.terms.get(target) {
            let [x, y] = row.rhs.map(|value| {
                let coordinate = value / coefficient;
                assert!(
                    coordinate.is_integer(),
                    "expected an integer coordinate for {target}"
                );
                isize::try_from(coordinate.to_integer()).unwrap()
            });
            return (x, y);
        }
    }
    panic!("clues do not determine {target}");
}

fn main() {
    let instructions = parse(include_str!("input-real"));
    let (x, y) = locate(&instructions, "SHOVEL");
    println!("Part 1: {x},{y}");

    let (x, y) = locate(&instructions, "X");
    println!("Part 2: {x},{y}");
}
