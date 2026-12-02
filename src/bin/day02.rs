fn conv_num(input: &str) -> i32 {
    match input {
        "r" => 0,
        "o" => 1,
        "y" => 2,
        "g" => 3,
        "b" => 4,
        "v" => 5,
        _ => unreachable!(),
    }
}

fn get_distance(curr: &str, inst: &str) -> u32 {
    let mut dis = conv_num(inst) - conv_num(curr);
    if dis <= 0 {
        dis += 6
    }

    dis as u32
}

fn part1(input: &str) -> u32 {
    let mut curr = "r";
    let mut total = 0;
    for ch in 0..input.len() {
        let inst = &input[ch..ch + 1];
        total += get_distance(curr, inst);
        curr = inst;
    }

    total
}

fn part2(input: &str) -> u32 {
    let mut new_inst = String::new();
    for ch in "rvbgyo".chars().into_iter() {
        let count = input.chars().filter(|&c| c == ch).count();
        new_inst.push_str(&ch.to_string().repeat(count));
    }
    part1(&new_inst)
}

fn main() {
    let input = include_str!("../../input/day02.txt").trim();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
