use std::num::TryFromIntError;

use crate::{
    aoc2019::intcode::Program,
    grid::{DeltaLoc, Loc, parse_grid},
    util::aoc_test,
};

pub fn part1(input: String) -> u64 {
    let mut p = input.parse::<Program>().unwrap();

    let puzzle = p
        .run()
        .unwrap()
        .iter()
        .map(|n| char::from_u32(u32::try_from(*n).ok()?))
        .collect::<Option<String>>()
        .unwrap();

    println!("{puzzle}");

    let grid = parse_grid(puzzle);

    let sum: usize = grid
        .iter_bounds((1, 1), (grid.h() - 1, grid.w() - 1))
        .with_coords()
        .filter_map(|((r, c), x)| {
            if *x == '#'
                && Loc::new(r, c)
                    .adj()
                    .iter()
                    .all(|l| grid.try_get(l.r, l.c) == Some('#'))
            {
                Some(r * c)
            } else {
                None
            }
        })
        .sum();
    sum as u64
}

pub fn part2(_input: String) -> u64 {
    0
}

aoc_test!("", 0, 0,);
