use std::collections::HashMap;

use crate::aoc2019::intcode::Program;
use crate::grid::{DeltaLoc, Loc};

fn paint(input: String, painted: &mut HashMap<Loc, i64>) {
    let mut cur = Loc::new(0, 0);
    let mut facing = DeltaLoc::new(-1, 0);

    let mut p = input.parse::<Program>().unwrap();

    loop {
        let res = p
            .run_with_input(&[*painted.get(&cur).unwrap_or(&0)])
            .unwrap();
        let out = res.output();

        painted.insert(cur, out[0]);
        facing = if out[1] == 0 {
            facing.rot_l()
        } else {
            facing.rot_r()
        };
        cur += facing;

        if res.is_finished() {
            break;
        }
    }
}

pub fn part1(input: String) -> u64 {
    let mut painted = HashMap::new();
    paint(input, &mut painted);
    painted.len() as u64
}

pub fn part2(input: String) -> u64 {
    let mut painted = HashMap::new();
    painted.insert(Loc::new(0, 0), 1);

    paint(input, &mut painted);

    let (min_r, max_r, min_c, max_c) = painted.keys().fold(
        (i64::MAX, i64::MIN, i64::MAX, i64::MIN),
        |(min_r, max_r, min_c, max_c), loc| {
            (
                min_r.min(loc.r),
                max_r.max(loc.r),
                min_c.min(loc.c),
                max_c.max(loc.c),
            )
        },
    );

    for r in min_r..=max_r {
        for c in min_c..=max_c {
            print!(
                "{}",
                if painted.get(&Loc::new(r, c)).unwrap_or(&0) == &1 {
                    '#'
                } else {
                    ' '
                }
            );
        }
        println!();
    }
    0
}
