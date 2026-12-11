pub fn run(input: &str) {
    let mut segments = input.lines();
    let seed = segments.next().unwrap().trim_prefix("Seed: ");
    let password_start: usize = segments
        .next()
        .unwrap()
        .trim_prefix("Password start: ")
        .parse::<usize>()
        .unwrap()
        - 1;
    let password_length: usize = segments
        .next()
        .unwrap()
        .trim_prefix("Password length: ")
        .parse()
        .unwrap();

    let minimum_string_length = password_start + password_length;
    let mut string = seed.to_string();
    for i in 1.. {
        if string.len() >= minimum_string_length {
            break;
        }
        let addition: String = string[i - 1..2 * i - 1].chars().rev().collect();
        string.push_str(&addition);
    }

    let password = &string[password_start..password_start + password_length];

    println!("{password}");
}
