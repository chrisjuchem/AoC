use std::collections::HashMap;

use crate::util::{SplitInto, aoc_test};

fn get_depth<'a>(
    orbiter: &'a str,
    depths: &mut HashMap<&'a str, u64>,
    parents: &HashMap<&str, &'a str>,
) -> u64 {
    if let Some(d) = depths.get(orbiter) {
        return *d;
    }

    let d = get_depth(parents[orbiter], depths, parents) + 1;
    depths.insert(orbiter, d);
    d
}

pub fn part1(input: String) -> u64 {
    let mut parents = HashMap::new();

    for (center, orbiter) in input.lines().map(|l| l.split_into(")")) {
        parents.insert(orbiter, center);
    }

    let mut depths = HashMap::new();
    depths.insert("COM", 0);

    parents
        .keys()
        .map(|o| get_depth(o, &mut depths, &parents))
        .sum()
}

pub fn part2(input: String) -> u64 {
    let mut parents = HashMap::new();

    for (center, orbiter) in input.lines().map(|l| l.split_into(")")) {
        parents.insert(orbiter, center);
    }

    let [mut you_chain, mut san_chain] = ["YOU", "SAN"].map(|mut start| {
        let mut chain = vec![];
        while let Some(p) = parents.get(start) {
            chain.push(p);
            start = p
        }
        chain
    });

    while you_chain[you_chain.len() - 1] == san_chain[san_chain.len() - 1] {
        you_chain.pop();
        san_chain.pop();
    }

    (you_chain.len() + san_chain.len()) as u64
}

aoc_test!(
    "COM)B
B)C
C)D
D)E
E)F
B)G
G)H
D)I
E)J
J)K
K)L
",
    42,
    "COM)B
B)C
C)D
D)E
E)F
B)G
G)H
D)I
E)J
J)K
K)L
K)YOU
I)SAN",
    4,
);
