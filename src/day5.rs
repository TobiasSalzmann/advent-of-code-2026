use std::collections::HashSet;
use std::str::FromStr;
use crate::util::AdventHelper;
use itertools::Itertools;


pub fn main() {
    let advent = AdventHelper::from_file_name(file!());
    let buttons: &Vec<Button> = &advent.parse_sequences_from_strings(" ")[0];

    advent.part1("Result: {}", part1(buttons));
    advent.part1("Result: {}", part2(buttons));
}

fn part1(buttons: &Vec<Button>) -> u32 {
    let mut reach = HashSet::new();
    reach.insert(0);
    for _ in 0..3 {
        let new = step(buttons, &mut reach);
        for n in &new {
            reach.insert(*n);
        }
    }
    reach.iter().sum()
}

fn part2(buttons: &Vec<Button>) -> u32 {
    let mut reach = HashSet::new();
    reach.insert(0);
    loop {
        let new = step(buttons, &mut reach);
        let old_size = reach.len();
        for n in &new {
            if *n < 10000 {
                reach.insert(*n);
            }
        }
        if old_size == reach.len() {
            break
        }
    }
    reach.iter().sum()
}

fn step(buttons: &Vec<Button>, reach: &HashSet<u32>) -> HashSet<u32> {
    let mut new = HashSet::new();
    for number in reach {
        for button in buttons {
            new.insert(apply(button, number));
        }
    }
    new
}
fn apply(button: &Button, number: &u32) -> u32 {
    match button {
        Button::Replace(a, b) => number.to_string().replace(a.to_string().chars().next().unwrap(), b.to_string().as_str()).parse::<u32>().unwrap(),
        Button::Times(a) => number * a,
        Button::Append(a) => 10*number + a,
        Button::Oct => format!("{:o}", number).parse::<u32>().unwrap(),
        Button::Backspace => number / 10,
        Button::Div(a) => number / a
    }
}

enum Button {
    Replace(u32, u32),
    Times(u32),
    Append(u32),
    Oct,
    Backspace,
    Div(u32)
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix("[").unwrap().strip_suffix("]").unwrap().clone();
        match s {
            "oct" => Ok(Button::Oct),
            "bksp" => Ok(Button::Backspace),
            _ if s.starts_with("*") => Ok(Button::Times(s.strip_prefix("*").unwrap().parse().unwrap())),
            _ if s.starts_with("/") => Ok(Button::Div(s.strip_prefix("/").unwrap().parse().unwrap())),
            _ if s.contains("->") => Ok(Button::Replace(s[0..1].parse().unwrap(), s[3..4].parse().unwrap())),
            _ => Ok(Button::Append(s.parse().unwrap()))
        }
    }
}