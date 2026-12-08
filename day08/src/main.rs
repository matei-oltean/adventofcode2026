fn get_input(is_test: bool) -> (Vec<char>, usize, usize) {
    if is_test {
        ("abcde".chars().collect(), 60, 8)
    } else {
        ("vnjqwtdb".chars().collect(), 1683, 16)
    }
}

fn main() {
    let (mut seed, password_start, password_length) = get_input(/*is_test*/ true);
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
