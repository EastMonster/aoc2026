use std::{collections::HashMap, str::FromStr};

use aoc2026::read_into_vec;
use regex::regex;

enum Relation {
    At(i32, i32),
    From(String, i32, i32),
    Between(String, String),
}

impl FromStr for Relation {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        use Relation::*;

        let re_at = regex!(r"\w+ is at (\d+),(\d+)");
        let re_from = regex!(r"\w+ is ([+-]\d+),([+-]\d+) from (\w+)");

        if let Some(c) = re_at.captures(s) {
            Ok(At(
                c.get(1).unwrap().as_str().parse().unwrap(),
                c.get(2).unwrap().as_str().parse().unwrap(),
            ))
        } else if let Some(c) = re_from.captures(s) {
            Ok(From(
                c.get(3).unwrap().as_str().into(),
                c.get(1).unwrap().as_str().parse().unwrap(),
                c.get(2).unwrap().as_str().parse().unwrap(),
            ))
        } else {
            let s: Vec<&str> = s.split_whitespace().collect();

            Ok(Between(s[3].into(), s[5].into()))
        }
    }
}

fn search(map: &HashMap<&str, &String>, point: &str) -> (i32, i32) {
    use Relation::*;

    let inst = map.get(point).unwrap();
    let rel = inst.parse::<Relation>().unwrap();
    match rel {
        At(x, y) => (x, y),
        From(s, x, y) => {
            let (sx, sy) = search(map, &s);
            (sx + x, sy + y)
        }
        Between(a, b) => {
            let (ax, ay) = search(map, &a);
            let (bx, by) = search(map, &b);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    }
}

fn part1(input: &[String]) -> (i32, i32) {
    let mut map = HashMap::new();

    for line in input {
        let point = line.split_once(" ").unwrap().0;
        map.insert(point, line);
    }

    search(&map, "SHOVEL")
}

fn part2(input: &[String]) -> (i32, i32) {
    todo!()
}

fn main() {
    let input: Vec<String> = read_into_vec(include_str!("../../input/day07.txt").trim());
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}
