use std::collections::{HashMap, HashSet};

use crate::{
    grid::Loc,
    util::{SplitInto, aoc_test, test_val},
};

pub fn mk_grid(input: &str) -> Vec<Vec<&str>> {
    let mut edges = HashMap::new();

    for l in input.lines() {
        let (a, bs) = l.split_into("-");
        for b in bs.split(",") {
            edges.entry(a).or_insert(HashSet::new()).insert(b);
            edges.entry(b).or_insert(HashSet::new()).insert(a);
        }
    }

    let mut counts = HashMap::new();
    for es in edges.values() {
        *counts.entry(es.len()).or_insert(0) += 1;
    }

    let w = counts.get(&3).unwrap() / 4 + 2;

    let corner = edges
        .iter()
        .find_map(|(k, v)| (v.len() == 2).then_some(*k))
        .unwrap();

    let mut grid = vec![vec![""; w]; w];
    grid[0][0] = corner;
    let mut next_to_corner = edges.get(corner).unwrap().iter();
    grid[1][0] = next_to_corner.next().unwrap();
    grid[0][1] = next_to_corner.next().unwrap();

    let depth = 2;
    for d in depth..w {
        grid[0][d] = edges
            .get(grid[0][d - 1])
            .unwrap()
            .iter()
            .copied()
            .find(|n| *n != grid[0][d - 2] && [2, 3].contains(&edges.get(n).unwrap().len()))
            .unwrap();
        grid[d][0] = edges
            .get(grid[d - 1][0])
            .unwrap()
            .iter()
            .copied()
            .find(|n| *n != grid[d - 2][0] && [2, 3].contains(&edges.get(n).unwrap().len()))
            .unwrap();

        for i in 1..d {
            // w = 5
            // d = 4
            // above = 0,4 4,0
            //     x,y
            // i=1 1,3
            // i=2 2,2
            // i=3 3,1
            let x = i;
            let y = d - i;
            let n1 = grid[x][y - 1];
            let n2 = grid[x - 1][y];

            grid[x][y] = edges[n1]
                .intersection(&edges[n2])
                .filter(|e| **e != grid[x - 1][y - 1])
                .next()
                .unwrap();
        }
    }

    for d in w..w * 2 {
        let m = d - w + 1;
        for i in m..w {
            // w = 5
            // d = 5    6    7    8
            // m = 1    2
            // i=1 1,4  2,4  3,4  4,4
            // i=2 2,3  3,3  4,3
            // i=3 3,2  4,2
            // i=4 4,1

            let x = i;
            let y = d - i;
            let n1 = grid[x][y - 1];
            let n2 = grid[x - 1][y];

            grid[x][y] = edges[n1]
                .intersection(&edges[n2])
                .filter(|e| **e != grid[x - 1][y - 1])
                .next()
                .unwrap();
        }
    }
    grid
}

pub fn part1(input: String) -> u64 {
    let grid = mk_grid(&input);
    let w = grid.len();
    grid[w / 2][w / 2].parse().unwrap()
}

pub fn part2(input: String) -> String {
    let grid = mk_grid(&input);
    let w = grid.len();

    test_val!(target, "7", "2026");

    let mut locs = HashMap::new();
    for x in 0..w {
        for y in 0..w {
            if ["1", "2", "3", target].contains(&grid[x][y]) {
                locs.insert(grid[x][y], Loc::new(x, y));
            }
        }
    }

    test_val!(coord1, Loc::new(11, 20), Loc::new(47, 30));
    test_val!(coord2, Loc::new(10, 22), Loc::new(29, 59));
    test_val!(coord3, Loc::new(12, 20), Loc::new(56, 35));

    let dr = coord1.r - coord2.r; // 1
    let dc = coord1.c - coord2.c; // -2

    fn rotate<'a>(i: impl Iterator<Item = (&'a str, Loc)>) -> impl Iterator<Item = (&'a str, Loc)> {
        i.map(|(n, l)| (n, Loc::new(l.c, -l.r)))
    }
    fn flip<'a>(i: impl Iterator<Item = (&'a str, Loc)>) -> impl Iterator<Item = (&'a str, Loc)> {
        i.map(|(n, l)| (n, Loc::new(l.r, -l.c)))
    }
    for i in 0..8 {
        let real_dr = locs["1"].r - locs["2"].r;
        let real_dc = locs["1"].c - locs["2"].c;

        if dc == real_dc && dr == real_dr {
            let r_off = coord3.r - locs["3"].r;
            let c_off = coord3.c - locs["3"].c;
            return format!("{},{}", locs[target].r + r_off, locs[target].c + c_off);
        }

        if i == 3 {
            locs = flip(locs.into_iter()).collect()
        } else {
            locs = rotate(locs.into_iter()).collect()
        }
    }
    panic!("bad case");
}

aoc_test!(
    "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
    6,
    String::from("12,22"),
);
