use std::collections::{HashMap, HashSet};

use crate::grid::{DeltaLoc, Loc};
use crate::util::{SplitInto, aoc_test};

fn wire_points(wire: &str) -> (HashSet<Loc>, HashMap<Loc, u64>) {
    let mut points = HashSet::new();
    let mut dists = HashMap::new();

    let mut cur = Loc::new(0, 0);
    let mut steps = 0;

    for segment in wire.split(",") {
        let (dir, n) = segment.split_at(1);

        let n = n.parse().unwrap();
        let d = match dir {
            "R" => DeltaLoc::new(0, 1),
            "L" => DeltaLoc::new(0, -1),
            "U" => DeltaLoc::new(-1, 0),
            "D" => DeltaLoc::new(1, 0),
            _ => panic!("unkown dir"),
        };

        for _ in 0usize..n {
            cur += d;
            steps += 1;
            points.insert(cur);
            dists.insert(cur, steps);
        }
    }

    (points, dists)
}

fn find_intersection(input: String, mut f: impl Copy + FnMut(&(&Loc, u64)) -> u64) -> u64 {
    let (wire1, wire2) = input.split_into("\n");
    let (pts1, d1) = wire_points(wire1);
    let (pts2, d2) = wire_points(wire2);

    let closest = pts1
        .intersection(&pts2)
        .map(|loc| (loc, d1[&loc] + d2[&loc]))
        .min_by_key(f)
        .unwrap();
    f(&closest)
}

pub fn part1(input: String) -> u64 {
    find_intersection(input, |(l, _)| (l.r.abs() + l.c.abs()) as u64)
}

pub fn part2(input: String) -> u64 {
    find_intersection(input, |(_, steps)| *steps)
}

aoc_test!(
    "R75,D30,R83,U83,L12,D49,R71,U7,L72
U62,R66,U55,R34,D71,R55,D58,R83",
    159,
    610,
);
