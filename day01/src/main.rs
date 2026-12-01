use std::fs;

use std::collections::HashMap;

fn main() {
    let mut counts = HashMap::new();

    fs::read_to_string("./input/01")
        .unwrap()
        .trim()
        .lines()
        .for_each(|x| {
            let num: usize = x.parse().unwrap();
            *counts.entry(num).or_insert(0) += 1;
        });

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|a| std::cmp::Reverse(a.1));

    println!("{}", entries[..3].iter().fold(1, |acc, &(i, _)| acc * i));

    println!(
        "{}",
        entries[entries.len() - 3..]
            .iter()
            .fold(1, |acc, &(i, _)| acc * i)
    )
}
