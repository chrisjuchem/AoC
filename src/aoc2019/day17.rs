use crate::aoc2019::intcode::Program;
use crate::grid::{DeltaLoc, Loc, parse_grid};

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

    // Part 2 investigation
    let mut cur = grid.find(&'^').unwrap();
    let mut dir = DeltaLoc::new(-1, 0);
    let mut steps = vec![];
    loop {
        let ahead = cur + dir;
        if grid.try_get(ahead.r, ahead.c) == Some('#') {
            steps.push('1');
            cur += dir;
        } else {
            let l = cur + dir.rot_l();
            let r = cur + dir.rot_r();

            if grid.try_get(l.r, l.c) == Some('#') {
                steps.push('L');
                dir = dir.rot_l();
            } else if grid.try_get(r.r, r.c) == Some('#') {
                steps.push('R');
                dir = dir.rot_r();
            } else {
                break;
            }
        }
    }
    print_steps(&steps);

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

fn print_steps(steps: &[char]) {
    let mut n = 0;
    for c in steps {
        match c {
            '1' => n += 1,
            other => {
                if n > 0 {
                    print!("{n}");
                    n = 0;
                }
                print!("{other}");
            }
        }
    }
    if n > 0 {
        print!("{n}");
    }
    println!();
    println!();
}

pub fn part2(mut input: String) -> i64 {
    input.replace_first("1", "2");

    // B: L8R10L10
    // C: R10L8L8L10
    // B: L8R10L10
    // A: L4L6L8L8
    // C: R10L8L8L10
    // A:L4L6L8L8
    // B: L8R10L10
    // A: L4L6L8L8
    // C: R10L8L8L10
    // A: L4L6L8L8
    let input_ascii = "B,C,B,A,C,A,B,A,C,A\nL,4,L,6,L,8,L,8\nL,8,R,10,L,10\nR,10,L,8,L,8,L,10\nn\n"
        .chars()
        .map(|c| c as i64)
        .collect();

    let mut p = input.parse::<Program>().unwrap().with_input(input_ascii);

    let output = p.run().unwrap();

    // let parsed = output
    //     .iter()
    //     .map(|n| char::from_u32(u32::try_from(*n).ok()?))
    //     .collect::<Option<String>>()
    //     .unwrap();

    // println!("{parsed}");

    output[output.len() - 1]
}
