mod part1;
mod part2;

use std::{env, fs};

fn main() {
    let mut args = env::args().skip(1);
    let part = args
        .next()
        .map(|p| p.parse::<u32>().expect("part must be a number"))
        .unwrap_or(1);
    
    let full_run = args.next().is_some_and(|s| s == "full");

    let input = if full_run {
        fs::read_to_string("src/bin/day6/input.txt").unwrap()
    } else if part == 2 {
        fs::read_to_string("src/bin/day6/test_input2.txt")
            .or_else(|_| fs::read_to_string("src/bin/day6/test_input.txt"))
            .unwrap()
    } else {
        fs::read_to_string("src/bin/day6/test_input.txt").unwrap()
    };

    if part == 1 {
        part1::run(input.trim());
    } else {
        part2::run(input.trim());
    }
}

