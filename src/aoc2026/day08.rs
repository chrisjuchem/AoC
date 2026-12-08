use num::integer::Roots;

use crate::util::{CollectVec, aoc_test};

pub fn part1(input: String) -> String {
    let mut params = input.lines().map(|l| l.split(": ").nth(1).unwrap());
    let mut seed = String::from(params.next().unwrap());
    let start: usize = params.next().unwrap().parse::<usize>().unwrap() - 1;
    let len: usize = params.next().unwrap().parse().unwrap();

    for i in 0.. {
        let copy = seed.chars().skip(i).take(i + 1).collect_vec();
        seed.extend(copy.into_iter().rev());

        if seed.len() >= start + len {
            return String::from(&seed[start..start + len]);
        }
    }

    unreachable!();
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
struct Src {
    it: usize,
    n: usize,
}

#[allow(dead_code)]
fn experiment() {
    let mut seed = "abcde"
        .chars()
        .enumerate()
        .map(|(i, c)| (c, vec![i], Src { it: 0, n: 0 }))
        .collect_vec();

    for it in 1..11 {
        let copy = seed.iter().skip(it - 1).take(it).cloned().collect_vec();
        for (n, (c, mut is, _src)) in copy.into_iter().rev().enumerate() {
            is.insert(0, seed.len());
            seed.push((c, is, Src { it, n }));
        }
    }

    for x in seed {
        println!("{x:?}");
    }
    // Outputs:
    // ('a', [0], Src { it: 0, n: 0 })
    // ('b', [1], Src { it: 0, n: 0 })
    // ('c', [2], Src { it: 0, n: 0 })
    // ('d', [3], Src { it: 0, n: 0 })
    // ('e', [4], Src { it: 0, n: 0 })
    // ('a', [5, 0], Src { it: 1, n: 0 })
    // ('c', [6, 2], Src { it: 2, n: 0 })
    // ('b', [7, 1], Src { it: 2, n: 1 })
    // ('e', [8, 4], Src { it: 3, n: 0 })
    // ('d', [9, 3], Src { it: 3, n: 1 })
    // ('c', [10, 2], Src { it: 3, n: 2 })
    // ('c', [11, 6, 2], Src { it: 4, n: 0 })
    // ('a', [12, 5, 0], Src { it: 4, n: 1 })
    // ('e', [13, 4], Src { it: 4, n: 2 })
    // ('d', [14, 3], Src { it: 4, n: 3 })
    // ('e', [15, 8, 4], Src { it: 5, n: 0 })
    // ('b', [16, 7, 1], Src { it: 5, n: 1 })
    // ('c', [17, 6, 2], Src { it: 5, n: 2 })
    // ('a', [18, 5, 0], Src { it: 5, n: 3 })
    // ('e', [19, 4], Src { it: 5, n: 4 })
    // ('c', [20, 10, 2], Src { it: 6, n: 0 })
    // ('d', [21, 9, 3], Src { it: 6, n: 1 })
    // ('e', [22, 8, 4], Src { it: 6, n: 2 })
    // ('b', [23, 7, 1], Src { it: 6, n: 3 })
    // ('c', [24, 6, 2], Src { it: 6, n: 4 })
    // ('a', [25, 5, 0], Src { it: 6, n: 5 })
    // ('a', [26, 12, 5, 0], Src { it: 7, n: 0 })
    // ('c', [27, 11, 6, 2], Src { it: 7, n: 1 })
    // ('c', [28, 10, 2], Src { it: 7, n: 2 })
    // ('d', [29, 9, 3], Src { it: 7, n: 3 })
    // ('e', [30, 8, 4], Src { it: 7, n: 4 })
    // ('b', [31, 7, 1], Src { it: 7, n: 5 })
    // ('c', [32, 6, 2], Src { it: 7, n: 6 })
    // ('d', [33, 14, 3], Src { it: 8, n: 0 })
    // ('e', [34, 13, 4], Src { it: 8, n: 1 })
    // ('a', [35, 12, 5, 0], Src { it: 8, n: 2 })
    // ('c', [36, 11, 6, 2], Src { it: 8, n: 3 })
    // ('c', [37, 10, 2], Src { it: 8, n: 4 })
    // ('d', [38, 9, 3], Src { it: 8, n: 5 })
    // ('e', [39, 8, 4], Src { it: 8, n: 6 })
    // ('b', [40, 7, 1], Src { it: 8, n: 7 })
    // ('b', [41, 16, 7, 1], Src { it: 9, n: 0 })
    // ('e', [42, 15, 8, 4], Src { it: 9, n: 1 })
    // ('d', [43, 14, 3], Src { it: 9, n: 2 })
    // ('e', [44, 13, 4], Src { it: 9, n: 3 })
    // ('a', [45, 12, 5, 0], Src { it: 9, n: 4 })
    // ('c', [46, 11, 6, 2], Src { it: 9, n: 5 })
    // ('c', [47, 10, 2], Src { it: 9, n: 6 })
    // ('d', [48, 9, 3], Src { it: 9, n: 7 })
    // ('e', [49, 8, 4], Src { it: 9, n: 8 })
    // ('a', [50, 18, 5, 0], Src { it: 10, n: 0 })
    // ('c', [51, 17, 6, 2], Src { it: 10, n: 1 })
    // ('b', [52, 16, 7, 1], Src { it: 10, n: 2 })
    // ('e', [53, 15, 8, 4], Src { it: 10, n: 3 })
    // ('d', [54, 14, 3], Src { it: 10, n: 4 })
    // ('e', [55, 13, 4], Src { it: 10, n: 5 })
    // ('a', [56, 12, 5, 0], Src { it: 10, n: 6 })
    // ('c', [57, 11, 6, 2], Src { it: 10, n: 7 })
    // ('c', [58, 10, 2], Src { it: 10, n: 8 })
    // ('d', [59, 9, 3], Src { it: 10, n: 9 })

    // need fn with
    // 59 -> (10, 9) -> 9
    // 56 -> (10, 6) -> 12
    // 50 -> (10, 0) -> 18
    // 49 -> (9, 8) -> 8
}

fn predict(mut idx: usize, orig: &str) -> &str {
    // iteration   1  2  3  4  5  6
    // pred_idx    5  6  8 11 15 20
    // - len orig  0  1  3  6 10 15 https://oeis.org/A000217 inverse: https://oeis.org/A003056 (sqrtint(8*n+1)-1)\2

    loop {
        if idx < orig.len() {
            return &orig[idx..idx + 1];
        }

        let n = idx - orig.len();
        let copied_in_iteration_idx = ((8 * n + 1).sqrt() - 1) / 2; // 0 indexed, experiment was 1 indexed
        let iteration_started_at = (copied_in_iteration_idx * (copied_in_iteration_idx + 1)) / 2;
        let iteration_step = n - iteration_started_at;

        idx = 2 * copied_in_iteration_idx - iteration_step;
    }
}

pub fn part2(input: String) -> String {
    let mut params = input.lines().map(|l| l.split(": ").nth(1).unwrap());
    let seed = String::from(params.next().unwrap());
    let start: usize = params.next().unwrap().parse::<usize>().unwrap() - 1 + 100000000000000;
    let len: usize = params.next().unwrap().parse().unwrap();

    (start..start + len).map(|i| predict(i, &seed)).collect()
}

aoc_test!(
    "Seed: abcde
Password start: 60
Password length: 8",
    String::from("dceacbed"),
    String::from("edebcaac"),
);
