use aoc2026::read_into_vec;

fn part1(seed: &str, start: usize, len: usize) -> String {
    let mut product = seed.to_string();
    let mut n = 1;

    while product.len() < start + len {
        let slice: String = product[n - 1..2 * n - 1].chars().rev().collect();
        product.push_str(&slice);
        n += 1;
    }

    product[start - 1..start + len - 1].into()
}

fn get_letter(seed: &str, index: u64) -> char {
    let seed_len = seed.len() as u64;
    if index < seed_len as u64 {
        return seed.chars().nth(index as usize).unwrap();
    }
    let n = ((2.0 * (index as f64 + 1.0 - seed_len as f64 + 0.25)).sqrt() - 0.5).ceil() as u64;
    let len_n = seed_len as u64 + ((n * n + n) / 2);

    return get_letter(seed, len_n - 1 - index + n - 1);
}

fn part2(seed: &str, start: usize, len: usize) -> String {
    let mut res = String::new();
    let start = start + 100000000000000;
    for i in (start - 1)..(start - 1 + len) {
        res.push(get_letter(seed, i as u64));
    }

    res
}

fn main() {
    let input: Vec<String> = read_into_vec(include_str!("../../input/day08.txt").trim());
    let seed = input[0].split_whitespace().last().unwrap();
    let start = input[1]
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = input[2]
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    println!("Part 1: {}", part1(seed, start, length));
    println!("Part 2: {}", part2(seed, start, length));
}
