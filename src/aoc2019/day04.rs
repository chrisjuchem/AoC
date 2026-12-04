use crate::util::{SplitInto, aoc_test};
use std::str::FromStr;

pub fn part1(input: String) -> u64 {
    let (n1, n2) = input.split_into("-");

    (u64::from_str(n1.trim()).unwrap()..u64::from_str(n2.trim()).unwrap())
        .map(|mut n| {
            let d6 = n % 10;
            n = n / 10;
            let d5 = n % 10;
            n = n / 10;
            let d4 = n % 10;
            n = n / 10;
            let d3 = n % 10;
            n = n / 10;
            let d2 = n % 10;
            n = n / 10;
            let d1 = n % 10;

            (d1 <= d2
                && d2 <= d3
                && d3 <= d4
                && d4 <= d5
                && d5 <= d6
                && (d1 == d2 || d2 == d3 || d3 == d4 || d4 == d5 || d5 == d6)) as u64
        })
        .sum()
}

pub fn part2(input: String) -> u64 {
    let (n1, n2) = input.split_into("-");

    (u64::from_str(n1.trim()).unwrap()..u64::from_str(n2.trim()).unwrap())
        .map(|mut n| {
            let d6 = n % 10;
            n = n / 10;
            let d5 = n % 10;
            n = n / 10;
            let d4 = n % 10;
            n = n / 10;
            let d3 = n % 10;
            n = n / 10;
            let d2 = n % 10;
            n = n / 10;
            let d1 = n % 10;

            (d1 <= d2
                && d2 <= d3
                && d3 <= d4
                && d4 <= d5
                && d5 <= d6
                && ((d1 == d2 && d2 != d3)
                    || (d1 != d2 && d2 == d3 && d3 != d4)
                    || (d2 != d3 && d3 == d4 && d4 != d5)
                    || (d3 != d4 && d4 == d5 && d5 != d6)
                    || (d4 != d5 && d5 == d6))) as u64
        })
        .sum()
}

aoc_test!("128392-643281", 2050, 1390,);
