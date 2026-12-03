use std::{collections::HashMap, env, fs, println};

fn part1(input: &str) {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in input.lines() {
        let num: i32 = line.parse().unwrap();
        counts.entry(num).and_modify(|c| *c += 1).or_default();
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|e| -e.1);

    println!("{}", entries[0].0 * entries[1].0 * entries[2].0);
}

fn part2(input: &str) {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in input.lines() {
        let num: i32 = line.parse().unwrap();
        counts.entry(num).and_modify(|c| *c += 1).or_default();
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|e| e.1);

    println!("{}", entries[0].0 * entries[1].0 * entries[2].0);
}

fn main() {
    let mut args = env::args().skip(1);
    let part = args
        .next()
        .map(|p| p.parse::<u32>().expect("part must be a number"))
        .unwrap_or(1);
    let full_run = args.next().is_some_and(|s| s == "full");

    let input_file = if full_run {
        "input.txt"
    } else {
        "test_input.txt"
    };
    let input = fs::read_to_string(format!("src/bin/day1/{input_file}")).unwrap();

    if part == 1 {
        part1(&input);
    } else {
        part2(&input);
    }
}
