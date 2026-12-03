// use std::{env, fs};

// pub fn run_day(day: u32, part1: impl FnOnce(&str), part2: impl FnOnce(&str)) {
//     let mut args = env::args();
//     let part = args.next().and_then(|p| p.parse::<u32>().ok()).unwrap_or(1);
//     let full_run = args.next().is_some_and(|s| s == "full");

//     let input_file = if full_run {
//         "input.txt"
//     } else {
//         "test_input.txt"
//     };
//     let input = fs::read_to_string(format!("src/bin/day{day}/{input_file}")).unwrap();

//     if part == 1 {
//         part1(&input);
//     } else {
//         part2(&input);
//     }
// }
