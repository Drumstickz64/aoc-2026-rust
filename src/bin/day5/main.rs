use std::{collections::HashSet, env, fs, str::FromStr};

use itertools::Itertools;

fn part1(input: &str) {
    let buttons: Vec<Button> = input
        .split(" ")
        .map(|s| s.parse::<Button>().unwrap())
        .collect();

    let mut numbers = HashSet::new();

    for button in buttons.iter().copied() {
        numbers.insert(test_button_combination(&[button]));
    }

    for comb in buttons.iter().cartesian_product(buttons.iter()) {
        numbers.insert(test_button_combination(&[*comb.0, *comb.1]));
    }

    for comb in (0..3)
        .map(|_| buttons.iter().copied())
        .multi_cartesian_product()
    {
        numbers.insert(test_button_combination(&comb));
    }

    println!("{}", numbers.iter().sum::<i32>());
}

fn part2(_input: &str) {
    todo!()
}

fn test_button_combination(comb: &[Button]) -> i32 {
    let mut microwave = Microwave::default();
    for button in comb.iter().copied() {
        microwave.press(button);
    }

    microwave.value
}

#[derive(Debug, Default)]
struct Microwave {
    value: i32,
}

impl Microwave {
    fn press(&mut self, button: Button) {
        match button {
            Button::Append(n) => self.append(n),
            Button::Multiply(n) => self.multiply(n),
            Button::Divide(n) => self.divide(n),
            Button::Replace(a, b) => self.replace(a, b),
            Button::Octal => self.octal(),
            Button::Backspace => self.backspace(),
        }
    }

    fn append(&mut self, number: i32) {
        if self.value == 0 {
            self.value = number;
        } else {
            self.value = format!("{}{}", self.value, number).parse().unwrap();
        }
    }

    fn multiply(&mut self, number: i32) {
        self.value *= number;
    }

    fn divide(&mut self, number: i32) {
        self.value /= number;
    }

    fn octal(&mut self) {
        self.value = format!("{:o}", self.value).parse().unwrap();
    }

    fn replace(&mut self, a: char, b: char) {
        self.value = self
            .value
            .to_string()
            .replace(a, &b.to_string())
            .parse()
            .unwrap();
    }

    fn backspace(&mut self) {
        let mut digits = self.value.to_string();
        digits.pop();
        self.value = digits.parse().unwrap_or(0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(char, char),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "[oct]" => Self::Octal,
            "[bksp]" => Self::Backspace,
            s if s.contains("->") => {
                Self::Replace(s.chars().nth(1).unwrap(), s.chars().nth(4).unwrap())
            }
            s if s.starts_with("[*") => {
                Self::Multiply(s.chars().nth(2).unwrap().to_digit(10).unwrap() as i32)
            }
            s if s.starts_with("[/") => {
                Self::Divide(s.chars().nth(2).unwrap().to_digit(10).unwrap() as i32)
            }
            s => Self::Append(s.chars().nth(1).unwrap().to_digit(10).unwrap() as i32),
        })
    }
}

fn main() {
    let mut args = env::args().skip(1);
    let part = args
        .next()
        .map(|p| p.parse::<u32>().expect("part must be a number"))
        .unwrap_or(1);
    let full_run = args.next().is_some_and(|s| s == "full");

    let input = if full_run {
        fs::read_to_string("src/bin/day5/input.txt").unwrap()
    } else if part == 2 {
        fs::read_to_string("src/bin/day5/test_input2.txt")
            .or_else(|_| fs::read_to_string("src/bin/day5/test_input.txt"))
            .unwrap()
    } else {
        fs::read_to_string("src/bin/day5/test_input.txt").unwrap()
    };

    if part == 1 {
        part1(input.trim());
    } else {
        part2(input.trim());
    }
}
