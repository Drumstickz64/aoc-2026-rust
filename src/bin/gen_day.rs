use std::{env, fs, io, println};

const TEMPLATE: &str = r#"use std::{env, fs};

fn part1(input: &str) {

}

fn part2(input: &str) {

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
    let input = fs::read_to_string(format!("src/bin/day{{DAY}}/{input_file}")).unwrap();

    if part == 1 {
        part1(input.trim());
    } else {
        part2(input.trim());
    }
}

"#;

fn main() -> io::Result<()> {
    let day = env::args()
        .nth(1)
        .expect("must provide a day")
        .parse::<u32>()
        .expect("day must be a number");

    let day_str = TEMPLATE.replace("{{DAY}}", &day.to_string());
    let day_dir_path = format!("src/bin/day{day}");

    if fs::exists(&day_dir_path)? {
        println!("day already exists, exiting");
        return Ok(());
    }

    fs::create_dir_all(&day_dir_path)?;
    fs::write(format!("{day_dir_path}/main.rs"), day_str)?;
    fs::File::create(format!("{day_dir_path}/input.txt"))?;
    fs::File::create(format!("{day_dir_path}/test_input.txt"))?;

    Ok(())
}
