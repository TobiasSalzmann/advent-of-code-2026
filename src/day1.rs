use crate::util::AdventHelper;
#[allow(unused_imports)]
use itertools::Itertools;

#[allow(unused_variables)]
pub fn main() {
    let advent = AdventHelper::from_file_name(file!());
    let ids: Vec<u32> = advent.parse_from_strings();

    advent.part1(
        "Result: {}",
        part1(&ids),
    );

    advent.part2(
        "Result: {}",
        part2(&ids),
    );
}

fn part1(ids: &Vec<u32>) -> u32 {
    let counts = ids.into_iter().counts();
    counts.into_iter()
        .k_largest_by_key(3, |it| it.1)
        .map(|it| it.0)
        .product()
}

fn part2(ids: &Vec<u32>) -> u32 {
    let counts = ids.into_iter().counts();
    counts.into_iter()
        .k_smallest_by_key(3, |it| it.1)
        .map(|it| it.0)
        .product()
}