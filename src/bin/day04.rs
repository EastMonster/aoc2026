fn compare(code: &[u8], seg: &[u8]) -> bool {
    code.iter()
        .zip(seg.iter())
        .all(|(&a, &b)| a == b || a == b'?' || b == b'?')
}

fn part1(input: &str) -> usize {
    let mut count = 0;

    for bar in input.lines() {
        let mut len = 1;

        'outer: while len <= bar.len() {
            let mut code: Vec<u8> = vec![b'?'; len];
            for seg in bar.as_bytes().chunks(len) {
                if compare(&code, seg) {
                    for (c1, &c2) in code.iter_mut().zip(seg.iter()) {
                        if *c1 == b'?' && c2 != b'?' {
                            *c1 = c2;
                        }
                    }
                } else {
                    len += 1;
                    continue 'outer;
                }
            }
            count += len;
            break;
        }
    }
    count
}

fn part2(input: &str) -> usize {
    part1(&input.lines().collect::<String>())
}

fn main() {
    let input = include_str!("../../input/day04.txt").trim();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
