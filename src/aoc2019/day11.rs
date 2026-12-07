use std::collections::HashMap;

use crate::aoc2019::intcode::Program;
use crate::grid::{DeltaLoc, Loc, bounds};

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

    let (min, max) = bounds(painted.keys());

    for r in min.r..=max.r {
        for c in min.c..=max.c {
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
