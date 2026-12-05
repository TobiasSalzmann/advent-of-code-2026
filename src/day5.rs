use std::collections::HashSet;
use std::str::FromStr;
use crate::util::AdventHelper;
use itertools::Itertools;
use lib_advent_macro::ParseFromStr;
use prse::Parse;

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

#[derive(Parse, ParseFromStr)]
enum Button {
    #[prse = "[{}->{}]"]
    Replace(u32, u32),
    #[prse = "[*{}]"]
    Times(u32),
    #[prse = "[{}]"]
    Append(u32),
    #[prse = "[oct]"]
    Oct,
    #[prse = "[bksp]"]
    Backspace,
    #[prse = "[/{}]"]
    Div(u32)
}