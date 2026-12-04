use std::{env, fs};

fn color_rank(color: char) -> i32 {
    match color {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Unknown color: {color}"),
    }
}

fn part1(input: &str) {
    let mut total_dist = 0;
    let mut current_rank = 1;

    for rank in input.chars().map(color_rank) {
        let mut dist = rank - current_rank;
        if dist < 1 {
            dist += 6;
        }

        total_dist += dist;
        current_rank = rank;
    }

    println!("{total_dist}");
}

fn part2(input: &str) {
    let colors = "rvbgyo";
    let mut counts = [0; 6];
    for color in input.chars() {
        let index = color_rank(color) as usize - 1;
        counts[index] += 1;
    }

    let mut output = String::new();
    for color in colors.chars() {
        let count = counts[color_rank(color) as usize - 1];
        for _ in 0..count {
            output.push(color);
        }
    }

    part1(&output);
}

fn main() {
    let mut args = env::args().skip(1);
    let part = args
        .next()
        .map(|p| p.parse::<u32>().expect("part must be a number"))
        .unwrap_or(1);
    let full_run = args.next().is_some_and(|s| s == "full");

    let input_file = if full_run {
        "input.txt".to_string()
    } else {
        format!("test_input{part}.txt")
    };
    let input = fs::read_to_string(format!("src/bin/day2/{input_file}")).unwrap();

    if part == 1 {
        part1(&input);
    } else {
        part2(&input);
    }
}
