use std::collections::HashMap;

use aoc2026::read_into_vec;

fn get_sorted_vec(input: &[u32]) -> Vec<(u32, i32)> {
    let mut map = HashMap::new();
    
    for n in input {
        if let Some(x) = map.get_mut(n) {
            *x += 1;
        } else {
            map.insert(*n, 1);
        }
    }

    let mut vec: Vec<(u32, i32)> = Vec::new(); 
    for (k, v) in map.iter() {
        vec.push((*k, *v));
    }

    vec
}

fn part1(input: &[u32]) -> u32 {
    let mut vec = get_sorted_vec(input);
    vec.sort_by(|a, b| b.1.cmp(&a.1));
    
    vec[0].0 * vec[1].0 * vec[2].0
}

fn part2(input: &[u32]) -> u32 {
    let mut vec = get_sorted_vec(input);
    vec.sort_by(|a, b| a.1.cmp(&b.1));
    
    vec[0].0 * vec[1].0 * vec[2].0
}

fn main() {
    let input: Vec<u32> = read_into_vec(include_str!("../../input/day01.txt"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}