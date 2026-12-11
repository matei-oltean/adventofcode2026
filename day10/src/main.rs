use std::{
    collections::{HashSet, VecDeque},
    fs,
};

struct Lake {
    map: Vec<Vec<u32>>,
    robots: Vec<(usize, usize)>,
}

fn solve(lake: &Lake) -> usize {
    lake.robots
        .iter()
        .map(|(i, j)| {
            let mut step = 0;
            let mut pos = vec![(*i, *j)];
            let mut seen = HashSet::from([(*i, *j)]);
            let mut found = false;
            while !found {
                step += 1;
                let mut new_pos: Vec<(usize, usize)> = Vec::new();
                for (x, y) in pos {
                    for (dx, dy) in vec![(1, 0), (-1, 0), (0, 1), (0, -1)].iter() {
                        let point = (
                            x.checked_add_signed(*dx).unwrap(),
                            y.checked_add_signed(*dy).unwrap(),
                        );
                        if !seen.contains(&point) {
                            let v = lake.map[point.0][point.1];
                            if v == 1 {
                                found = true;
                                break;
                            }
                            if v == 2 {
                                seen.insert(point);
                                new_pos.push(point);
                            }
                        }
                    }
                }
                pos = new_pos;
            }
            step
        })
        .sum()
}

fn solve_part_2(lake: &Lake) -> usize {
    let mut found = vec![false; lake.robots.len()];
    let mut step = 0;
    let mut positions: Vec<Vec<(usize, usize)>> = lake.robots.iter().map(|&x| vec![x]).collect();
    println!("{:?}", positions);
    while !found.iter().all(|&x| x) {
        println!("{:?}", found);
        step += 1;
        for item in &mut found {
            *item = false;
        }
        for (i, pos) in &mut positions.iter_mut().enumerate() {
            let mut new_pos: Vec<(usize, usize)> = Vec::new();
            for (x, y) in pos.iter() {
                for (dx, dy) in vec![(1, 0), (-1, 0), (0, 1), (0, -1)].iter() {
                    let point = (
                        x.checked_add_signed(*dx).unwrap(),
                        y.checked_add_signed(*dy).unwrap(),
                    );
                    let v = lake.map[point.0][point.1];
                    match v {
                        1 => {
                            found[i] = true;
                            new_pos.push(point);
                        }
                        2 => {
                            new_pos.push(point);
                        }
                        _ => (),
                    }
                }
            }
            *pos = new_pos;
        }
    }
    println!("{}", step);
    step
}

fn main() {
    let mut lines: VecDeque<String> = fs::read_to_string("./input/test")
        .unwrap()
        .lines()
        .map(|x| x.to_string())
        .collect();

    let mut i = 0;
    let mut lakes: Vec<Lake> = Vec::new();
    let mut cur_map: Vec<Vec<u32>> = Vec::new();
    let mut cur_robots: Vec<(usize, usize)> = Vec::new();
    while let Some(line) = lines.pop_front() {
        if line.is_empty() {
            lakes.push(Lake {
                map: std::mem::take(&mut cur_map),
                robots: std::mem::take(&mut cur_robots),
            });
            i = 0;
            continue;
        }
        cur_map.push(
            line.chars()
                .enumerate()
                .map(|(j, x)| match x {
                    '#' => 0,
                    'S' => 1,
                    '@' => {
                        cur_robots.push((i, j));
                        2
                    }
                    _ => 2,
                })
                .collect(),
        );
        i += 1;
    }
    lakes.push(Lake {
        map: std::mem::take(&mut cur_map),
        robots: std::mem::take(&mut cur_robots),
    });

    println!("{}", lakes.iter().map(|x| solve(x)).product::<usize>());
    println!(
        "{}",
        lakes.iter().map(|x| solve_part_2(x)).product::<usize>()
    );
}
