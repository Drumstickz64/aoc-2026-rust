use std::{env, fs, io, println};

const DAY_TEMPLATE: &str = r#"mod part1;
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
        fs::read_to_string("src/bin/day{{DAY}}/input.txt").unwrap()
    } else if part == 2 {
        fs::read_to_string("src/bin/day{{DAY}}/test_input2.txt")
            .or_else(|_| fs::read_to_string("src/bin/day{{DAY}}/test_input.txt"))
            .unwrap()
    } else {
        fs::read_to_string("src/bin/day{{DAY}}/test_input.txt").unwrap()
    };

    if part == 1 {
        part1::run(input.trim());
    } else {
        part2::run(input.trim());
    }
}

"#;

const PART_TEMPLATE: &str = r#"pub fn run(_input: &str) {
    todo!()
}
"#;

fn main() -> io::Result<()> {
    let day = env::args()
        .nth(1)
        .expect("must provide a day")
        .parse::<u32>()
        .expect("day must be a number");

    let day_str = DAY_TEMPLATE.replace("{{DAY}}", &day.to_string());
    let day_dir_path = format!("src/bin/day{day}");

    if fs::exists(&day_dir_path)? {
        println!("day already exists, exiting");
        return Ok(());
    }

    fs::create_dir_all(&day_dir_path)?;
    fs::write(format!("{day_dir_path}/main.rs"), day_str)?;
    fs::write(format!("{day_dir_path}/part1.rs"), PART_TEMPLATE)?;
    fs::write(format!("{day_dir_path}/part2.rs"), PART_TEMPLATE)?;
    fs::File::create(format!("{day_dir_path}/input.txt"))?;
    fs::File::create(format!("{day_dir_path}/test_input.txt"))?;

    Ok(())
}
