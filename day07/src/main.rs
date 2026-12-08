use std::{collections::HashMap, fs};

fn get_positions(
    position: &str,
    lines: &HashMap<String, String>,
    positions: &mut HashMap<String, (i32, i32)>,
) {
    println!("Find {}", position);
    if positions.contains_key(position) {
        return;
    }
    let pos = lines.get(position).unwrap();
    // println!("{}", position);
    if pos.starts_with("between ") {
        let parsed = pos.replace("between ", "");
        // println!("{}", parsed);
        let lr: Vec<_> = parsed.split(" and ").collect();
        // println!("{}", lr[0]);
        // println!("{}", lr[1]);
        get_positions(lr[0], lines, positions);
        get_positions(lr[1], lines, positions);
        let (x1, y1) = positions.get(lr[0]).unwrap();
        let (x2, y2) = positions.get(lr[1]).unwrap();
        positions.insert(position.to_string(), ((x1 + x2) / 2, (y1 + y2) / 2));
    } else {
        if pos.starts_with("at ") {
            let reparsed = pos.replace("at ", "");
            let p: Vec<i32> = reparsed.split(',').map(|x| x.parse().unwrap()).collect();
            positions.insert(position.to_string(), (p[0], p[1]));
        } else {
            let s: Vec<_> = pos.split(" from ").collect();
            // println!("From {}", s[1]);
            get_positions(s[1], lines, positions);
            let pos: Vec<i32> = s[0].split(",").map(|x| x.parse().unwrap()).collect();
            let (x, y) = positions.get(s[1]).unwrap();
            positions.insert(position.to_string(), (x + pos[0], y + pos[1]));
        }
    }
}

fn get_position(lines: &HashMap<String, String>) {
    let mut positions = HashMap::new();
    get_positions("SHOVEL", lines, &mut positions);
    let (x, y) = positions.get("SHOVEL").unwrap();
    println!("{},{}", x, y);
    // get_positions("X", lines, &mut positions);
    // let (x2, y2) = positions.get("X").unwrap();
    // println!("{},{}", x2, y2);
}

fn main() {
    let lines: HashMap<String, String> = fs::read_to_string("./input/07")
        .unwrap()
        .lines()
        .map(|l| {
            let s: Vec<_> = l.split(" is ").collect();
            (s[0].to_string(), s[1].to_string())
        })
        .collect();

    get_position(&lines);
}
