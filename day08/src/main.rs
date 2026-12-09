fn get_input(is_test: bool, is_part2: bool) -> (Vec<char>, usize, usize) {
    if is_test {
        (
            "abcde".chars().collect(),
            60 + if is_part2 { 100000000000000 } else { 0 },
            8,
        )
    } else {
        (
            "vnjqwtdb".chars().collect(),
            1683 + if is_part2 { 100000000000000 } else { 0 },
            16,
        )
    }
}

fn naive_algo(is_test: bool) {
    let (mut seed, password_start, password_length) = get_input(is_test, false);
    let mut i = 0;
    while seed.len() < password_length + password_start {
        let mut to_append: Vec<_> = seed[i..2 * i + 1].iter().clone().copied().rev().collect();
        seed.append(&mut to_append);
        i += 1;
    }
    println!(
        "{}",
        seed[password_start - 1..password_start + password_length - 1]
            .iter()
            .collect::<String>()
    );
}

fn best_algo(is_test: bool) {
    let (mut seed, password_start, password_length) = get_input(is_test, true);
    let original_l = seed.len();
    let mut num_op = 0;
    while num_op * (num_op + 1) / 2 + seed.len() < password_start + password_length {
        num_op += 1;
    }
    let mut i = 0;
    while seed.len() < 2 * num_op + 1 {
        let mut to_append: Vec<_> = seed[i..2 * i + 1].iter().clone().copied().rev().collect();
        seed.append(&mut to_append);
        i += 1;
    }

    let start = password_start - num_op * (num_op - 1) / 2 - original_l;
    let r: Vec<char> = seed[num_op - 1..2 * (num_op - 1) + 1]
        .iter()
        .cloned()
        .rev()
        .collect();
    println!(
        "{}",
        r[start - 1..start + password_length - 1]
            .iter()
            .collect::<String>()
    );
}

fn main() {
    naive_algo(false);
    best_algo(false);
}
