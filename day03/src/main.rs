use std::{cmp::min, fs};

fn count_squares(forest: &[Vec<char>]) -> usize {
    let mut count = 0;
    for i in 0..forest.len() {
        for j in 0..forest[i].len() {
            if forest[i][j] != '#' {
                continue;
            }
            for k in 1..min(forest.len() - i, forest[i].len() - j) {
                if forest[i + k][j] == '#' && forest[i][j + k] == '#' && forest[i + k][j + k] == '#'
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn count_rotated_squares(forest: &[Vec<char>]) -> usize {
    let mut count = 0;
    for i in 0..forest.len() {
        for j in 0..forest[i].len() {
            if forest[i][j] != '#' {
                continue;
            }
            for k in 1..min(forest.len() - i, forest[i].len() - j) {
                for r in 0isize.. {
                    let bounds = vec![
                        (
                            (i + k).checked_add_signed(r),
                            (j + k).checked_add_signed(-r),
                        ),
                        (Some(i + k), j.checked_add_signed(-r)),
                        (i.checked_add_signed(r), Some(j + k)),
                    ];
                    if bounds.iter().any(|&(x, y)| {
                        x.is_none()
                            || y.is_none()
                            || x.unwrap() >= forest.len()
                            || y.unwrap() >= forest.len()
                    }) {
                        break;
                    }
                    if bounds
                        .into_iter()
                        .all(|(x, y)| forest[x.unwrap()][y.unwrap()] == '#')
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    let input: Vec<Vec<_>> = fs::read_to_string("./input/03")
        .unwrap()
        .lines()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect();

    println!("{}", count_squares(&input));
    println!("{}", count_rotated_squares(&input));
}
