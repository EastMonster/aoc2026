use std::{fmt::Debug, str::FromStr};

pub fn read_into_vec<T: FromStr>(input: &str) -> Vec<T>
where
    T::Err: Debug,
{
    read_into_vec_by(input, |line| line.parse::<T>().unwrap())
}

pub fn read_into_vec_by<T: FromStr, F>(input: &str, f: F) -> Vec<T>
where
    T::Err: Debug,
    F: Fn(&str) -> T,
{
    input.lines().map(|line| f(line)).collect()
}

pub fn read_as_grid(input: &str) -> Vec<&[u8]> {
    let mut vec = Vec::new();
    for line in input.lines() {
        vec.push(line.as_bytes())
    }

    vec
}
