use std::fs;

fn get_cost(code: &[char]) -> usize {
    for i in 1..code.len() {
        let mut pattern = vec!['?'; i];
        let mut go_on = true;
        let mut j = 0;
        while go_on && j < code.len() {
            let p = &mut pattern[j % i];
            let ch = code[j];
            if *p == '?' {
                *p = ch;
            }
            j += 1;
            go_on = ch == '?' || *p == ch;
        }
        if go_on {
            return i;
        }
    }
    code.len()
}

fn main() {
    let input: Vec<_> = fs::read_to_string("./input/04")
        .unwrap()
        .trim()
        .lines()
        .map(|c| c.chars().collect::<Vec<char>>())
        .collect();
    println!(
        "Part 1: {}",
        input.iter().fold(0, |acc, code| acc + get_cost(code))
    );
    let flattened: Vec<_> = input.into_iter().flatten().collect();
    println!("Part 2: {}", get_cost(&flattened));
}
