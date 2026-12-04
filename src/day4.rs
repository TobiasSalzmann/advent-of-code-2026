use crate::util::AdventHelper;
#[allow(unused_imports)]
use itertools::Itertools;


#[allow(unused_variables)]
pub fn main() {
    let advent = AdventHelper::from_file_name(file!());
    let codes = advent.parse_grid();

    advent.part1("Result: {}", part1(&codes));
    advent.part2("Result: {}", part2(&codes));
}

fn part1(grid: &Vec<Vec<char>>) -> usize {
    grid.iter().map(|code| min_match(code)).sum()
}

fn part2(codes: &Vec<Vec<char>>) -> usize {
    let combined_code = codes.iter().flatten().cloned().collect_vec();
    min_match(&combined_code)
}

fn min_match(code: &Vec<char>) -> usize {
    'next_size: for len in 1..=code.len() {
        let chunks = code.chunks(len).collect_vec();
        let mut pattern = vec!['?'; len];
        for i in 0..len {
            for chunk in &chunks {
                if i >= chunk.len() || chunk[i] == '?' || chunk[i] == pattern[i] {
                    continue;
                } else if pattern[i] == '?' {
                    pattern[i] = chunk[i];
                } else {
                    continue 'next_size;
                }
            }
        }
        return len;
    }
    panic!()
}
