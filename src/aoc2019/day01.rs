use crate::util::aoc_test;
use std::str::FromStr;

pub fn part1(input: String) -> u64 {
    input
        .lines()
        .map(|l| u64::from_str(l).unwrap())
        .map(|n| n / 3 - 2)
        .sum()
}

pub fn part2(input: String) -> u64 {
    input
        .lines()
        .map(|l| i64::from_str(l).unwrap())
        .map(|mut n| {
            let mut fuel = 0;
            loop {
                n = n / 3 - 2;
                if n < 0 {
                    break;
                }
                fuel += n;
            }
            fuel as u64
        })
        .sum()
}

aoc_test!("100756", 33583, 50346);
