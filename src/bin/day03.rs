use aoc2026::read_as_grid;

fn part1(input: &[&[u8]]) -> u32 {
    let mut count = 0;
    for (i, line) in input.iter().enumerate() {
        for j in 0..line.len() {
            if line[j] == b'#' {
                let (mut dx, mut dy) = (1, 1);
                while i + dx < input.len() && j + dy < line.len() {
                    if input[i + dx][j] == b'#'
                        && line[j + dy] == b'#'
                        && input[i + dx][j + dy] == b'#'
                    {
                        count += 1;
                    }
                    dx += 1;
                    dy += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &[&[u8]]) -> u32 {
    let x_len = input.len();
    let y_len = input[0].len();
    let mut count = 0;
    for (i, line) in input.iter().enumerate() {
        for j in 0..y_len {
            if line[j] == b'#' {
                let (mut dx, mut dy) = (1, 1);

                while i + dx < x_len * 2 && j + dy < y_len * 2 {
                    for shift in 0..dx {
                        let x1 = (i + dx) as isize - shift as isize;
                        let y1 = j as isize - shift as isize;
                        let x2 = i + shift;
                        let y2 = (j + dy) as isize - shift as isize;
                        let x3 = i + dx;
                        let y3 = (j + dy) as isize - 2 * shift as isize;

                        if x1 < 0
                            || x1 as usize >= x_len
                            || y1 < 0
                            || y1 as usize >= y_len
                            || x2 >= x_len
                            || y2 < 0
                            || y2 as usize >= y_len
                            || x3 >= x_len
                            || y3 < 0
                            || y3 as usize >= y_len
                        {
                            continue;
                        }
                        if input[x1 as usize][y1 as usize] == b'#'
                            && input[x2][y2 as usize] == b'#'
                            && input[x3][y3 as usize] == b'#'
                        {
                            count += 1;
                        }
                    }
                    dx += 1;
                    dy += 1;
                }
            }
        }
    }

    count
}

fn main() {
    let input = read_as_grid(include_str!("../../input/day03.txt"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
