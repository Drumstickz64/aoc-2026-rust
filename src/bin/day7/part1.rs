use std::{collections::HashMap, str::FromStr};

use glam::{IVec2, ivec2};
use itertools::Itertools;

pub fn run(input: &str) {
    let mut instructions = HashMap::<&str, Instruction>::new();
    let mut memoized = HashMap::<&str, IVec2>::new();
    for line in input.lines() {
        let (location, instruction) = line.split(" is ").collect_tuple().unwrap();
        instructions.insert(location, instruction.parse().unwrap());
    }

    let pos = resolve("SHOVEL", &instructions, &mut memoized);

    println!("{},{}", pos.x, pos.y);
}

fn resolve<'a>(
    current: &'a str,
    instructions: &'a HashMap<&str, Instruction>,
    memoized: &mut HashMap<&'a str, IVec2>,
) -> IVec2 {
    if let Some(pos) = memoized.get(current) {
        return *pos;
    }

    let instruction = &instructions[current];
    let pos = match instruction {
        Instruction::Absolute(pos) => *pos,
        Instruction::Relative {
            offset,
            relative_to,
        } => resolve(relative_to, instructions, memoized) + offset,
        Instruction::Between(a, b) => {
            (resolve(a, instructions, memoized) + resolve(b, instructions, memoized)) / 2
        }
    };

    memoized.insert(current, pos);
    pos
}

fn parse_position(s: &str) -> IVec2 {
    let (x, y) = s
        .split(',')
        .map(|num_str| num_str.parse::<i32>().unwrap())
        .collect_tuple()
        .unwrap();

    ivec2(x, y)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    Absolute(IVec2),
    Relative { offset: IVec2, relative_to: String },
    Between(String, String),
}

impl FromStr for Instruction {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with("at") {
            let pos = parse_position(&s[3..]);

            Ok(Self::Absolute(pos))
        } else if s.starts_with("between") {
            let (a, b) = s[8..].split(" and ").collect_tuple().unwrap();

            Ok(Self::Between(a.to_string(), b.to_string()))
        } else {
            let (offset, relative_to) = s.split(" from ").collect_tuple().unwrap();
            let offset = parse_position(offset);

            Ok(Self::Relative {
                offset,
                relative_to: relative_to.to_string(),
            })
        }
    }
}
