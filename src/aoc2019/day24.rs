use std::collections::{HashMap, HashSet};
use std::fmt::Display;

use crate::grid::{Grid, Loc, parse_grid, parse_grid_with};
use crate::util::{aoc_test, test_val};

fn rating(g: &Grid<u64>) -> u64 {
    g.iter().enumerate().map(|(n, bug)| *bug << n).sum()
}

fn evolve(g: &mut Grid<u64>) {
    let reference = g.clone();

    for r in 0..g.h() {
        for c in 0..g.w() {
            let neighbors: u64 = Loc::new(r, c)
                .adj()
                .into_iter()
                .map(|l| reference.try_get(l.r, l.c).unwrap_or(0))
                .sum();
            match (g.get_mut(r, c), neighbors) {
                (bug @ 1, n) if n != 1 => *bug = 0,
                (bug @ 0, 1 | 2) => *bug = 1,
                _ => {}
            }
        }
    }
}

pub fn part1(input: String) -> u64 {
    let mut g = parse_grid_with(input, |c| (c == '#') as u64);

    let mut seen = HashSet::new();

    loop {
        let r = rating(&g);
        if seen.contains(&r) {
            return r;
        }

        seen.insert(r);
        evolve(&mut g);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Bug,
    WarpUp,
    WarpDown,
}
impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Cell::Empty => ".",
            Cell::Bug => "#",
            Cell::WarpUp => "U",
            Cell::WarpDown => "D",
        })
    }
}
fn new_level() -> Grid<Cell> {
    parse_grid_with(
        "UUUUUUU
U.....U
U.....U
U..D..U
U.....U
U.....U
UUUUUUU",
        |c| match c {
            'U' => Cell::WarpUp,
            'D' => Cell::WarpDown,
            _ => Cell::Empty,
        },
    )
}

type Levels = HashMap<i64, Grid<Cell>>;

fn evolve_levels(levels: &mut Levels) {
    let reference = levels.clone();

    let mut levels_to_create = HashSet::new();

    for (depth, lvl) in levels.iter_mut() {
        for r in 1..6 {
            for c in 1..6 {
                let neighbors: u64 = Loc::new(r, c)
                    .adj()
                    .into_iter()
                    .map(|l| match reference.get(depth).unwrap().get(l.r, l.c) {
                        Cell::Empty => 0,
                        Cell::Bug => 1,
                        Cell::WarpUp => match reference.get(&(depth + 1)) {
                            Some(up) => {
                                let up_r = match l.r {
                                    0 => 2,
                                    6 => 4,
                                    _ => 3,
                                };
                                let up_c = match l.c {
                                    0 => 2,
                                    6 => 4,
                                    _ => 3,
                                };
                                (up.get(up_r, up_c) == Cell::Bug) as u64
                            }
                            None => 0,
                        },
                        Cell::WarpDown => match reference.get(&(depth - 1)) {
                            Some(down) => {
                                let down_locs: Vec<_> = if r == 3 {
                                    let down_c = if c == 2 { 1 } else { 5 };
                                    (1..6).map(|down_r| Loc::new(down_r, down_c)).collect()
                                } else {
                                    // c == 3
                                    let down_r = if r == 2 { 1 } else { 5 };
                                    (1..6).map(|down_c| Loc::new(down_r, down_c)).collect()
                                };

                                down_locs
                                    .into_iter()
                                    .map(|down_l| {
                                        (down.get(down_l.r, down_l.c) == Cell::Bug) as u64
                                    })
                                    .sum()
                            }
                            None => 0,
                        },
                    })
                    .sum();
                match (lvl.get_mut(r, c), neighbors) {
                    (bug @ Cell::Bug, n) if n != 1 => {
                        *bug = Cell::Empty;
                    }
                    (bug @ Cell::Empty, 1 | 2) => {
                        *bug = Cell::Bug;
                        for k in [depth + 1, depth - 1] {
                            if !reference.contains_key(&k) {
                                levels_to_create.insert(k);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    for l in levels_to_create {
        assert!(levels.insert(l, new_level()).is_none());
    }
}

pub fn part2(input: String) -> u64 {
    let mut levels = HashMap::new();

    let g = parse_grid(input);
    let mut lvl0 = new_level();
    for r in 0..5 {
        for c in 0..5 {
            if r == 2 && c == 2 {
                continue;
            }
            let val = if g.get(r, c) == '#' {
                Cell::Bug
            } else {
                Cell::Empty
            };
            lvl0.set(r + 1, c + 1, val);
        }
    }

    levels.insert(-1, new_level());
    levels.insert(0, lvl0);
    levels.insert(1, new_level());

    test_val!(iters, 10, 200);
    for _ in 0..iters {
        evolve_levels(&mut levels);
    }

    levels
        .iter()
        .flat_map(|(_, g)| g.iter())
        .map(|cell| (*cell == Cell::Bug) as u64)
        .sum()
}

aoc_test!(
    "....#
#..#.
#..##
..#..
#....",
    2129920,
    99,
);
