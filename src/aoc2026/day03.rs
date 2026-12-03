use crate::grid;

pub fn part1(input: String) -> u64 {
    let grid = grid::parse_grid_with(input, |c| match c {
        '#' => true,
        '.' => false,
        other => panic!("invalid char '{other}'"),
    });

    let mut count = 0;

    let w = grid.w();
    let h = grid.h();

    for c in 0..w {
        for r in 0..h {
            if grid.get(r, c) {
                let shortest = (w - c).min(h - r);
                for n in 1..shortest {
                    if grid.get(r + n, c) && grid.get(r + n, c + n) && grid.get(r, c + n) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

pub fn part2(input: String) -> u64 {
    let grid = grid::parse_grid_with(input, |c| match c {
        '#' => true,
        '.' => false,
        other => panic!("invalid char '{other}'"),
    });

    // let mut count = 0;
    // let w = grid.w() as isize;
    // let h = grid.h() as isize;
    // for c in 0..w {
    //     for r in 0..h {
    //         if grid.get(r, c) {
    //             for r2 in r..h {
    //                 for c2 in c + 1..w {
    //                     if grid.get(r2, c2) {
    //                         let x = c2 - c;
    //                         let y = r2 - r;
    //                         if let Some(true) = grid.try_get(r + x, c - y)
    //                         && let Some(true) = grid.try_get(r2 + x, c2 - y)
    //                         {
    //                             count += 1;
    //                         }
    //                     }
    //                 }
    //             }
    //         }
    //     }
    // }
    // count

    let w = grid.w();
    let h = grid.h();
    grid.iter()
        .with_coords()
        .filter_map(|((r, c), tree)| {
            let grid = &grid;
            tree.then(move || {
                grid.iter_bounds((r, c + 1), (h, w))
                    .with_coords()
                    .filter_map(move |((r2, c2), tree2)| {
                        tree2.then(|| ((r as isize, c as isize), (r2 as isize, c2 as isize)))
                    })
            })
        })
        .flatten()
        .map(|((r, c), (r2, c2))| {
            let x = c2 - c;
            let y = r2 - r;
            match (grid.try_get(r + x, c - y), grid.try_get(r2 + x, c2 - y)) {
                (Some(true), Some(true)) => 1,
                _ => 0,
            }
        })
        .sum()
}

mod tests {
    #[test]
    fn part1_a() {
        assert_eq!(
            super::part1(
                ".##..
.##.#
.....
#.##.
..##."
                    .into()
            ),
            2
        );
    }

    #[test]
    fn part1_b() {
        assert_eq!(
            super::part1(
                "#.#.#
.....
#.#.#
.....
#.#.#"
                    .into()
            ),
            5
        );
    }

    #[test]
    fn part1_c() {
        assert_eq!(
            super::part1(
                "#####
#####
#####
#####
#####"
                    .into()
            ),
            30
        );
    }

    #[test]
    fn part2_a() {
        assert_eq!(
            super::part2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
                    .into()
            ),
            6
        );
    }

    #[test]
    fn part2_b() {
        assert_eq!(
            super::part2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
                    .into()
            ),
            5
        );
    }

    #[test]
    fn part2_c() {
        assert_eq!(
            super::part2(
                "#######
#######
#######
#######
#######
#######
#######"
                    .into()
            ),
            196
        );
    }
}
