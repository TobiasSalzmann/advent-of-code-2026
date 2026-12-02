use crate::util::AdventHelper;
#[allow(unused_imports)]
use itertools::Itertools;

#[allow(unused_variables)]
pub fn main() {
    let advent = AdventHelper::from_file_name(file!());
    let steps: Vec<char> = advent.parse_whole::<String>().trim().chars().collect_vec();

    advent.part1("Result: {}", part1(&steps));

    advent.part2("Result: {}", part2(&steps));
}

fn part1(steps: &Vec<char>) -> usize {
    let mut dist = 0;
    for step in steps {
        let idx = idx(step);
        let current_rem = dist % 6;
        if idx == current_rem {
            dist += 6;
        } else {
            dist += (idx + 6 - current_rem) % 6;
        }
    }
    dist
}

fn part2(steps: &Vec<char>) -> usize {
    let mut steps = steps.clone();
    steps.sort_by_key(|c| (6 - idx(c)) % 6);
    part1(&steps)
}

fn idx(step: &char) -> usize {
    match step {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}
