use std::{collections::HashMap, fs};

fn get_dist(program: &str, pattern: &HashMap<char, usize>) -> usize {
    let mut pos = 0;
    program.chars().fold(0, |dist, c| {
        let new_pos = pattern.get(&c).unwrap();
        let d = (pattern.len() + new_pos - pos) % pattern.len();
        pos = *new_pos;
        dist + if d > 0 { d } else { pattern.len() }
    })
}

fn get_max_dist(program: &str, pattern: &HashMap<char, usize>) -> usize {
    let mut counts = HashMap::new();
    program.chars().for_each(|x| {
        *counts.entry(x).or_insert(0) += 1;
    });
    let mut cur = 'r';
    "oygbvr".chars().rev().fold(0, |acc, c| {
        if !counts.contains_key(&c) {
            return acc;
        }
        let next = (pattern.len() + pattern.get(&c).unwrap() - pattern.get(&cur).unwrap())
            % pattern.len()
            + 6 * (counts.get(&c).unwrap() - if cur == c { 0 } else { 1 });
        cur = c;
        acc + next
    })
}

fn main() {
    let program = fs::read_to_string("./input/02").unwrap();
    let pattern: HashMap<_, _> = "roygbv"
        .chars()
        .enumerate()
        .map(|(index, val)| (val, index))
        .collect();

    println!("{}", get_dist(&program, &pattern));
    println!("{}", get_max_dist(&program, &pattern));
}
