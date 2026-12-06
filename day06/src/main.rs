use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn get_center(graph: &HashMap<u32, HashSet<u32>>) -> u32 {
    let min_con = graph.values().map(|value| value.len()).min().unwrap();
    let mut frontier: Vec<HashSet<u32>> = graph
        .iter()
        .filter_map(|(key, value)| {
            if value.len() == min_con {
                let mut set = HashSet::new();
                set.insert(*key);
                Some(set)
            } else {
                None
            }
        })
        .collect();
    let mut seen = frontier.clone();
    loop {
        let mut intersects: Vec<HashSet<u32>> = seen
            .iter_mut()
            .enumerate()
            .map(|(i, seen_i)| {
                let new_frontier: HashSet<_> = frontier
                    .get(i)
                    .unwrap()
                    .iter()
                    .filter_map(|r| {
                        let s: HashSet<_> = graph
                            .get(r)
                            .unwrap()
                            .iter()
                            .filter_map(|next| {
                                // println!("{}: {} -> {}", i, r, next);
                                if !seen_i.contains(next) {
                                    seen_i.insert(*next);
                                    Some(*next)
                                } else {
                                    None
                                }
                            })
                            .collect();
                        if s.is_empty() { None } else { Some(s) }
                    })
                    .fold(HashSet::new(), |mut acc, s| {
                        acc.extend(&s);
                        acc
                    });
                frontier[i] = new_frontier.clone();
                new_frontier
            })
            .collect();
        let mut inter = intersects.pop().unwrap();
        intersects
            .iter()
            .for_each(|s| inter.retain(|k| s.contains(k)));
        if !inter.is_empty() {
            return *inter.iter().next().unwrap();
        }
    }
}

fn main() {
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    fs::read_to_string("./input/06")
        .unwrap()
        .trim()
        .lines()
        .for_each(|l| {
            let parts: Vec<_> = l.split('-').collect();
            let left: u32 = parts[0].parse().unwrap();
            graph.entry(left).or_default();
            parts[1].split(',').for_each(|r| {
                let num: u32 = r.parse().unwrap();
                graph.get_mut(&left).unwrap().insert(num);
                graph.entry(num).or_default();
                graph.get_mut(&num).unwrap().insert(left);
            });
        });

    println!("Part 1: {}", get_center(&graph));
}
