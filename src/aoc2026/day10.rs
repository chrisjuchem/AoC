use std::collections::{HashSet, VecDeque};

use crate::grid::{Grid, Loc, cardinal_dirs, parse_grid};
use crate::util::{CollectVec, aoc_test};

fn find_shelter_path_len(g: &Grid<char>, start: Loc) -> u64 {
    let mut q = VecDeque::new();
    q.push_back((start, 0));
    let mut seen = HashSet::new();
    seen.insert(start);
    loop {
        let (loc, steps) = q.pop_front().unwrap();

        match g.get(loc.r, loc.c) {
            'S' => return steps,
            '#' => continue,
            _ => {
                for n in loc.adj() {
                    if !seen.contains(&n) {
                        seen.insert(n);
                        q.push_back((n, steps + 1));
                    }
                }
            }
        }
    }
}

pub fn part1(input: String) -> u64 {
    input
        .split("\n\n")
        .map(parse_grid)
        .map(|g| {
            g.iter()
                .with_coords()
                .filter_map(|((r, c), cell)| {
                    if *cell == '@' {
                        Some(find_shelter_path_len(&g, Loc::new(r, c)))
                    } else {
                        None
                    }
                })
                .sum::<u64>()
        })
        .product()
}

fn find_shelter_path_len_for_many(g: &Grid<char>, starts: Vec<Loc>) -> u64 {
    let mut q = VecDeque::new();
    q.push_back((starts.clone(), 0));
    let mut seen = HashSet::new();
    seen.insert(starts);

    let mut d = 0;

    loop {
        let (locs, steps) = q.pop_front().unwrap();
        if steps > d {
            println!("reached depth {steps}: {locs:?}");
            d = steps;
        }

        for dir in cardinal_dirs() {
            let new_locs = locs
                .iter()
                .copied()
                .map(|loc| {
                    let new_loc = loc + dir;
                    match g.get(new_loc.r, new_loc.c) {
                        '#' => loc,
                        _ => new_loc,
                    }
                })
                .collect_vec();

            if new_locs.iter().all(|l| g.get(l.r, l.c) == 'S') {
                return steps + 1;
            }

            if !seen.contains(&new_locs) {
                seen.insert(new_locs.clone());
                q.push_back((new_locs, steps + 1));
            }
        }
    }
}

pub fn part2(input: String) -> u64 {
    input
        .split("\n\n")
        .map(parse_grid)
        .map(|g| {
            let bot_locs = g
                .iter()
                .with_coords()
                .filter_map(|((r, c), cell)| {
                    if *cell == '@' {
                        Some(Loc::new(r, c))
                    } else {
                        None
                    }
                })
                .collect_vec();
            find_shelter_path_len_for_many(&g, bot_locs)
        })
        .product()
}

aoc_test!(
    "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
    48384,
    21 * 16 * 34,
);
