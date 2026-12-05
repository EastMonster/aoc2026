use std::collections::HashSet;

fn parse(number: i32, inst: &str) -> i32 {
    let array = inst.as_bytes();
    match array[0] {
        b'0'..=b'9' => {
            if inst.contains("->") {
                number
                    .to_string()
                    .replace(
                        &(array[0] - b'0').to_string(),
                        &(array[3] - b'0').to_string(),
                    )
                    .parse::<i32>()
                    .unwrap()
            } else if number == 0 {
                inst.parse::<i32>().unwrap()
            } else {
                number * 10 + (array[0] - b'0') as i32
            }
        }
        b'*' => number * &inst[1..].parse::<i32>().unwrap(),
        b'/' => number / &inst[1..].parse::<i32>().unwrap(),
        b'o' => format!("{:o}", number).parse::<i32>().unwrap(),
        b'b' => number / 10,
        _ => 0,
    }
}

fn part1(input: &[String]) -> i32 {
    let mut nums = HashSet::new();
    for i in 0..input.len() {
        let i_tmp = parse(0, &input[i]);
        nums.insert(i_tmp);
        for j in 0..input.len() {
            let j_tmp = parse(i_tmp, &input[j]);
            nums.insert(j_tmp);
            for k in 0..input.len() {
                nums.insert(parse(j_tmp, &input[k]));
            }
        }
    }

    nums.iter().sum()
}

fn dfs(set: &mut HashSet<i32>, input: &[String], number: i32) {
    for inst in input {
        let res = parse(number, inst);
        if res != number && res <= 9999 && set.insert(res) {
            dfs(set, input, res);
        }
    }
}

fn part2(input: &[String]) -> i32 {
    let mut nums = HashSet::new();
    dfs(&mut nums, input, 0);
    nums.iter().sum()
}

fn main() {
    let input = include_str!("../../input/day05.txt").trim();
    let insts: Vec<String> = input
        .split_whitespace()
        .map(|c| c.replace("[", "").replace("]", ""))
        .collect();
    println!("Part 1: {}", part1(&insts));
    println!("Part 2: {}", part2(&insts));
}
