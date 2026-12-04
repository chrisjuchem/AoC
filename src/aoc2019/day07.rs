use std::cell::RefCell;

use crate::aoc2019::intcode::{Program, ProgramError};
use crate::util::aoc_test;

gen fn combos(n: i64) -> [i64; 5] {
    for a in n..n + 5 {
        for b in n..n + 5 {
            if b == a {
                continue;
            }
            for c in n..n + 5 {
                if [b, a].contains(&c) {
                    continue;
                }
                for d in n..n + 5 {
                    if [a, b, c].contains(&d) {
                        continue;
                    }
                    for e in n..n + 5 {
                        if [a, b, c, d].contains(&e) {
                            continue;
                        }
                        yield [a, b, c, d, e]
                    }
                }
            }
        }
    }
}

pub fn part1(input: String) -> u64 {
    let p = |i, amp| {
        let mut p = input.parse::<Program>().unwrap().with_input(vec![i, amp]);
        let out = p.run().unwrap();
        assert_eq!(out.len(), 1);
        println!("  {} {} -> {}", i, amp, out[0]);
        out[0]
    };

    let run_sequence = |order: [i64; 5]| {
        println!("{order:?}");
        order.iter().fold(0, |amp, i| p(*i, amp))
    };

    combos(0).map(run_sequence).max().unwrap() as u64
}

pub fn part2(input: String) -> u64 {
    let prog = |i| RefCell::new(input.parse::<Program>().unwrap().with_input(vec![i]));

    combos(5)
        .map(|order| {
            let ps = order.map(prog);

            let out = ps
                .iter()
                .enumerate()
                .cycle()
                .try_fold(vec![0], |args, (i, p)| {
                    let mut p = p.borrow_mut();
                    p.add_input(&args);
                    match p.run() {
                        Ok(_) => {
                            if i == 4 {
                                Err(p.drain_ouput())
                            } else {
                                Ok(p.drain_ouput())
                            }
                        }
                        Err(ProgramError::MissingInput) => Ok(p.drain_ouput()),
                        Err(e) => panic!("amp{i} error: {e:?}"),
                    }
                })
                .unwrap_err();
            out[out.len() - 1]
        })
        .max()
        .unwrap() as u64
}

aoc_test!(
    "3,23,3,24,1002,24,10,24,1002,23,-1,23,101,5,23,23,1,24,23,23,4,23,99,0,0",
    54321,
    "3,26,1001,26,-4,26,3,27,1002,27,2,27,1,27,26,27,4,27,1001,28,-1,28,1005,28,6,99,0,0,5",
    139629729,
);
