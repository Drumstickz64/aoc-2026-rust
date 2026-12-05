use std::{cmp, env, fs, println};

fn part1(input: &str) {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|row| row.chars().collect::<Vec<_>>())
        .collect();

    let mut square_count = 0;

    for y in 0..grid.len() - 1 {
        for x in 0..grid.len() - 1 {
            if grid[y][x] == '#' {
                square_count += count_squares_from_cell(x, y, &grid);
            }
        }
    }

    println!("{square_count}");
}

fn part2(input: &str) {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|row| row.chars().collect::<Vec<_>>())
        .collect();

    let mut square_count = 0;

    for y in 0..grid.len() - 1 {
        for x in 0..grid.len() - 1 {
            let search_dist = grid.len() - 1 - cmp::max(x, y);
            for i in 1..=search_dist {
                for r in 0..i {
                    // top-left
                    if grid[y][x + r] == '#'
                        // top-right
                        && grid[y + r][x + i] == '#'
                        // bottom-left
                        && grid[y + i - r][x] == '#'
                        // bottom-right
                        && grid[y + i][x + i - r] == '#'
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    println!("{square_count}");
}

fn count_squares_from_cell(x: usize, y: usize, grid: &[Vec<char>]) -> i32 {
    let mut count = 0;
    let search_dist = grid.len() - 1 - cmp::max(x, y);
    for i in 1..=search_dist {
        // top-right
        if grid[y][x + i] == '#'
            // bottom-left
            && grid[y + i][x] == '#'
            // bottom-right
            && grid[y + i][x + i] == '#'
        {
            count += 1;
        }
    }

    count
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
        format!("test_input{}.txt", if part == 1 { "" } else { "2" })
    };
    let input = fs::read_to_string(format!("src/bin/day3/{input_file}")).unwrap();

    if part == 1 {
        part1(input.trim());
    } else {
        part2(input.trim());
    }
}
