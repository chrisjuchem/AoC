use crate::util::ToCountMap;
use crate::util::aoc_test;

pub fn part1(input: String) -> u64 {
    let mut counts = input
        .lines()
        .map(|ln| ln.parse::<u64>().expect("parse num"))
        .to_count_map()
        .into_iter()
        .collect::<Vec<_>>();
    counts.sort_by_key(|(_num, count)| *count);
    counts
        .into_iter()
        .rev()
        .take(3)
        .map(|(num, _count)| num)
        .product()
}

pub fn part2(input: String) -> u64 {
    let mut counts = input
        .lines()
        .map(|ln| ln.parse::<u64>().expect("parse num"))
        .to_count_map()
        .into_iter()
        .collect::<Vec<_>>();
    counts.sort_by_key(|(_num, count)| *count);
    counts
        .into_iter()
        .take(3)
        .map(|(num, _count)| num)
        .product()
}

aoc_test!(
    "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
    186276,
    193050,
);
