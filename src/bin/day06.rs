use std::collections::{HashMap, HashSet};

use aoc2026::read_into_vec;

fn parse_connection(input: &[String]) -> HashMap<u32, HashSet<u32>> {
    let mut relation: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input {
        let (first, list) = line.split_once("-").unwrap();
        let first: u32 = first.parse().unwrap();
        let list: Vec<u32> = list.split(",").map(|n| n.parse::<u32>().unwrap()).collect();

        if let Some(k) = relation.get_mut(&first) {
            list.iter().for_each(|&n| {
                k.insert(n);
            });
        } else {
            relation.insert(first, HashSet::from_iter(list.clone()));
        }
        for n in list {
            if let Some(k) = relation.get_mut(&n) {
                k.insert(first);
            } else {
                let mut set = HashSet::new();
                set.insert(first);
                relation.insert(n, set);
            }
        }
    }

    relation
}

fn part1(input: &mut HashMap<u32, HashSet<u32>>) -> u32 {
    while input.len() != 1 {
        let need_to_remove_k: Vec<u32> = input
            .iter()
            .filter(|(_, v)| v.len() < 4)
            .map(|(&k, _)| k)
            .collect();
        for k in need_to_remove_k {
            input.remove(&k);
            input
                .iter_mut()
                .filter(|(_, v)| v.contains(&k))
                .for_each(|(_, v)| {
                    v.remove(&k);
                });
        }
    }

    for (k, _) in input {
        return *k;
    }
    unreachable!()
}

fn part2(input: &mut HashMap<u32, HashSet<u32>>) -> u32 {
    todo!()
}

fn main() {
    let input: Vec<String> = read_into_vec(include_str!("../../input/day06.txt").trim());
    let mut conn = parse_connection(&input);
    println!("Part 1: {}", part1(&mut conn.clone()));
    println!("Part 2: {}", part2(&mut conn));
}
