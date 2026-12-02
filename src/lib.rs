use std::{fmt::Debug, str::FromStr};

pub fn read_into_vec<T: FromStr>(input: &str) -> Vec<T>
where
    T::Err: Debug,
{
    input
        .lines()
        .map(|line| line.parse::<T>().unwrap())
        .collect()
}

pub fn read_into_vec_by<T: FromStr, F>(input: &str, f: F) -> Vec<T>
where
    T::Err: Debug,
    F: Fn(&str) -> T
{
    input
        .lines()
        .map(|line| f(line))
        .collect()
}