use std::{collections::HashSet, fs};

fn convert_to_int(num: &[u32]) -> u32 {
    num.iter().fold(0, |acc, n| 10 * acc + n)
}

fn convert_to_base(num: &mut u32, base: u32) -> Vec<u32> {
    let mut res = Vec::new();
    while *num != 0 {
        res.push(*num % base);
        *num /= base;
    }
    res.reverse();
    res
}

fn get_next(cur: &[u32], op: &[char]) -> Vec<u32> {
    if op[0] == 'b' {
        if cur.len() == 1 {
            return vec![0];
        }
        let mut new_arr = cur.to_vec();
        new_arr.pop();
        return new_arr;
    }
    if op[0] == 'o' {
        let mut num = convert_to_int(cur);
        return convert_to_base(&mut num, 8);
    }
    if op.len() == 1 {
        let num = op[0].to_digit(10).unwrap();
        if cur.len() == 1 && cur[0] == 0 {
            return vec![num];
        }
        let mut new_arr: Vec<_> = cur.to_vec();
        new_arr.push(num);
        return new_arr;
    }
    if op[1] == '-' {
        let num1 = op[0].to_digit(10).unwrap();
        let num2 = op[3].to_digit(10).unwrap();
        return cur
            .iter()
            .map(|x| if *x == num1 { num2 } else { *x })
            .collect();
    }

    let num1 = op[1].to_digit(10).unwrap();
    let mut num = convert_to_int(cur);

    if op[0] == '*' {
        num *= num1;
    } else {
        num /= num1;
    }

    convert_to_base(&mut num, 10)
}

fn get_new_presses(
    cur: &[u32],
    max_op: u32,
    operations: &[Vec<char>],
    obtained: &mut HashSet<u32>,
) {
    if 0 == max_op {
        return;
    }
    for op in operations {
        let new = get_next(cur, op);
        obtained.insert(convert_to_int(&new));
        get_new_presses(&new, max_op - 1, operations, obtained);
    }
}

fn get_possible_presses(cur: &[Vec<u32>], operations: &[Vec<char>], obtained: &mut HashSet<u32>) {
    let mut step_cur = Vec::new();
    for op in operations {
        step_cur.extend(cur.iter().filter_map(|c| {
            let new = get_next(c, op);
            if new.len() <= 4 && obtained.insert(convert_to_int(&new)) {
                Some(new)
            } else {
                None
            }
        }));
    }

    if !step_cur.is_empty() {
        get_possible_presses(&step_cur, operations, obtained);
    }
}

fn count_presses(operations: &[Vec<char>]) -> u32 {
    let mut obtained = HashSet::new();
    obtained.insert(0);
    let cur = vec![0];
    get_new_presses(&cur, 3, operations, &mut obtained);
    obtained.iter().sum()
}

fn count_possible_presses(operations: &[Vec<char>]) -> u32 {
    let mut obtained = HashSet::new();
    obtained.insert(0);
    let cur = vec![vec![0]];
    get_possible_presses(&cur, operations, &mut obtained);
    obtained.iter().sum()
}

fn main() {
    let op: Vec<_> = fs::read_to_string("./input/05")
        .unwrap()
        .trim()
        .split(" ")
        .map(|c| c[1..c.len() - 1].chars().collect::<Vec<char>>())
        .collect();

    println!("Part 1: {}", count_presses(&op));
    println!("Part 2: {}", count_possible_presses(&op));
}
