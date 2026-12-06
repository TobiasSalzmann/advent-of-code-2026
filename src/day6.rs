use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use crate::util::AdventHelper;
use itertools::Itertools;
use lib_advent_macro::ParseFromStr;
use prse::Parse;

pub fn main() {
    let advent = AdventHelper::from_file_name(file!());
    let nodes: Vec<Node> = advent.parse_from_strings();

    advent.part1("Result: {}", part1(&nodes));
}

fn part1(nodes: &Vec<Node>) -> u32 {
    let corners = corners(nodes);
    let mut ranks: HashMap<u32, usize> = HashMap::new();
    for id in corners {
        ranks.insert(id, 0);
    }
    loop {
        let mut inserted = false;
        for node in nodes {
            for neighbour in node.neighbours.iter() {
                if ranks.contains_key(&node.id) && !ranks.contains_key(&neighbour) {
                    ranks.insert(*neighbour, ranks[&node.id] + 1);
                    inserted = true;
                }
                if ranks.contains_key(&neighbour) && !ranks.contains_key(&node.id) {
                    ranks.insert(node.id, ranks[neighbour] + 1);
                    inserted = true;
                }
            }
        }

        if !inserted {
            break;
        }
    }
    *ranks.iter().max_by_key(|(id, rank)| *rank).unwrap().0
}

fn corners(nodes: &Vec<Node>) -> Vec<u32> {
    let mut degrees: HashMap<u32, usize> = HashMap::new();
    for node in nodes {
        *degrees.entry(node.id).or_insert(0) += node.neighbours.len();
        for neighbour in &node.neighbours {
            *degrees.entry(*neighbour).or_insert(0) += 1;
        }
    }
    degrees.into_iter()
        .filter_map(|(id, degree)| if degree == 2 { Some(id) } else { None }).collect_vec()
}

#[derive(Parse, ParseFromStr, Debug)]
#[prse = "{id}-{neighbours:,:}"]
struct Node {
    id: u32,
    neighbours: Vec<u32>,
}