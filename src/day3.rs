use crate::util::AdventHelper;
use array2d::Array2D;
#[allow(unused_imports)]
use itertools::Itertools;
use num::Integer;
use std::collections::HashSet;

#[allow(unused_variables)]
pub fn main() {
    let advent = AdventHelper::from_file_name(file!());
    let grid = advent.parse_grid_2d();

    advent.part1("Result: {}", part1(&grid));
    advent.part1("Result: {}", part2(&grid));
}

fn part1(grid: &Array2D<char>) -> usize {
    let points = extract_points(grid);
    let mut diagonals: Vec<Vec<&(i32, i32)>> = vec![vec![]; grid.num_rows() + grid.num_columns()];
    for point in points.iter() {
        diagonals[point.0 as usize + point.1 as usize].push(&point);
    }
    let mut count = 0;
    for diagonal in diagonals {
        for i in 0..diagonal.len() {
            for j in i + 1..diagonal.len() {
                if points.contains(&(diagonal[i].0, diagonal[j].1))
                    && points.contains(&(diagonal[j].0, diagonal[i].1))
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(grid: &Array2D<char>) -> usize {
    let points = extract_points(grid);
    let mut count = 0;
    for p1 in points.iter() {
        for p2 in points.iter() {
            if p1 != p2 && p2.0 > p1.0 && p2.1 >= p1.1 && is_rect(p1, p2, &points) {
                count += 1;
            }
        }
    }
    count
}

fn is_rect((x1, y1): &(i32, i32), (x2, y2): &(i32, i32), points: &HashSet<(i32, i32)>) -> bool {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let x3 = x1 + dy + x2;
    let y3 = y1 - dx + y2;
    let x4 = x1 - dy + x2;
    let y4 = y1 + dx + y2;
    if x3.is_odd() || y3.is_odd() || x4.is_odd() || y4.is_odd() {
        return false;
    }

    let rect = points.contains(&(x3 / 2, y3 / 2)) && points.contains(&(x4 / 2, y4 / 2));
    if rect {
        println!("({}, {}), ({}, {})", x1, y1, x2, y2);
    }
    rect
}

fn extract_points(grid: &Array2D<char>) -> HashSet<(i32, i32)> {
    let mut points: HashSet<(i32, i32)> = HashSet::new();
    for ((x, y), c) in grid.enumerate_column_major() {
        if *c == '#' {
            points.insert((x as i32, y as i32));
        }
    }
    points
}
