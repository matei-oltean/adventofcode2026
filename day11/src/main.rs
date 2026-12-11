use std::fs;

#[derive(PartialEq, Clone, Copy)]
enum Operation {
    Plus,
    Minus,
}

#[derive(Clone, Copy)]
struct Instruction {
    op: Operation,
    num: isize,
    condition: Option<char>,
    val: Option<isize>,
}

fn get_result(input: isize, instructions: &[Instruction]) -> isize {
    instructions.iter().fold(input, |acc, op| {
        if let Some(cond) = op.condition
            && ((cond == '<' && acc >= op.val.unwrap()) || (cond == '>' && acc <= op.val.unwrap()))
        {
            return acc;
        }
        match op.op {
            Operation::Plus => op.num + acc,
            Operation::Minus => op.num - acc,
        }
    })
}

fn merge_lines(instructions: &[Instruction]) -> Vec<Instruction> {
    let mut merged = Vec::new();
    let mut cur_instruction: Option<Instruction> = None;
    for ins in instructions {
        if ins.condition.is_some() {
            if let Some(i) = cur_instruction {
                merged.push(i);
            }
            merged.push(*ins);
            cur_instruction = None;
            continue;
        }
        if cur_instruction.is_none() {
            cur_instruction = Some(*ins);
            continue;
        }
        let cur = cur_instruction.unwrap();
        let next_op = if cur.op == ins.op {
            Operation::Plus
        } else {
            Operation::Minus
        };
        let next_num = if ins.op == Operation::Plus {
            ins.num + cur.num
        } else {
            ins.num - cur.num
        };
        cur_instruction = Some(Instruction {
            op: next_op,
            num: next_num,
            condition: None,
            val: None,
        });
    }
    if let Some(ins) = cur_instruction {
        merged.push(ins);
    }
    merged
}

fn find_result(
    lower_bound: isize,
    upper_bound: isize,
    target: isize,
    instructions: &[Instruction],
) -> usize {
    (lower_bound..upper_bound)
        .filter(|&x| get_result(x, instructions) == target)
        .count()
}

fn main() {
    let mut instructions: Vec<Instruction> = fs::read_to_string("./input/11")
        .unwrap()
        .lines()
        .map(|x| {
            let line = x.trim_prefix("acc = ");
            let op = if line.starts_with("acc") {
                Operation::Plus
            } else {
                Operation::Minus
            };
            let splitted: Vec<_> = line.split(" if ").collect();
            let mut cond: Option<char> = None;
            let mut val: Option<isize> = None;
            if splitted.len() == 2 {
                let parts: Vec<_> = splitted[1].split(" ").collect();
                cond = Some(parts[1].chars().next().unwrap());
                val = Some(parts[2].parse().unwrap());
            }
            let parts: Vec<_> = splitted[0].split(" ").collect();
            let num = if op == Operation::Plus {
                parts[2]
            } else {
                parts[0]
            };
            let toto = Instruction {
                op,
                num: num.parse().unwrap(),
                condition: cond,
                val,
            };
            toto
        })
        .collect();
    println!("Before merge {}", instructions.len());
    instructions = merge_lines(&instructions);
    println!("After merge {}", instructions.len());
    println!("Part 1: {}", get_result(2026, &instructions));
    let bound = 1_000_000_000;
    // let bound = 1_000_000_000_000_000;
    println!(
        "Part 2: {}",
        find_result(-bound, bound, 2026, &instructions)
    );
}
