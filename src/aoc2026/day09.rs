use std::fmt::Display;

use crate::grid::{DOWN, DeltaLoc, Grid, LEFT, Loc, RIGHT, UP, cardinal_dirs, parse_grid_with};
use crate::util::{CollectVec, aoc_test};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Obstruction,
    Unknown,
    Vertical,
    Horizontal,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl Trace {
    fn connects_to(&self, dir: DeltaLoc) -> bool {
        match dir {
            d if d == LEFT => [Trace::DownLeft, Trace::UpLeft, Trace::Horizontal].contains(self),
            d if d == UP => [Trace::UpRight, Trace::UpLeft, Trace::Vertical].contains(self),
            d if d == RIGHT => [Trace::DownRight, Trace::UpRight, Trace::Horizontal].contains(self),
            d if d == DOWN => [Trace::DownLeft, Trace::DownRight, Trace::Vertical].contains(self),
            _ => panic!("bad dir"),
        }
    }

    fn disconnected_from(&self, dir: DeltaLoc) -> bool {
        if *self == Trace::Obstruction {
            return true;
        }
        match dir {
            d if d == LEFT => [Trace::DownRight, Trace::UpRight, Trace::Vertical].contains(self),
            d if d == UP => [Trace::DownRight, Trace::DownLeft, Trace::Horizontal].contains(self),
            d if d == RIGHT => [Trace::DownLeft, Trace::UpLeft, Trace::Vertical].contains(self),
            d if d == DOWN => [Trace::UpLeft, Trace::UpRight, Trace::Horizontal].contains(self),
            _ => panic!("bad dir"),
        }
    }

    fn from_char(c: char) -> Self {
        match c {
            '#' => Trace::Obstruction,
            '.' => Trace::Unknown,
            '-' => Trace::Horizontal,
            '|' => Trace::Vertical,
            'F' => Trace::DownRight,
            'J' => Trace::UpLeft,
            'L' => Trace::UpRight,
            '7' => Trace::DownLeft,
            _ => panic!("bad char"),
        }
    }

    fn from_connections(mut d1: DeltaLoc, mut d2: DeltaLoc) -> Self {
        // order by dc first so dr takes precedence
        // order is Up, Left, Right, Down, d1 is first
        if d1.dc > d2.dc {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1.dr > d2.dr {
            std::mem::swap(&mut d1, &mut d2);
        }

        match (d1, d2) {
            (d1, d2) if d1 == UP && d2 == LEFT => Self::UpLeft,
            (d1, d2) if d1 == UP && d2 == RIGHT => Self::UpRight,
            (d1, d2) if d1 == UP && d2 == DOWN => Self::Vertical,
            (d1, d2) if d1 == LEFT && d2 == RIGHT => Self::Horizontal,
            (d1, d2) if d1 == LEFT && d2 == DOWN => Self::DownLeft,
            (d1, d2) if d1 == RIGHT && d2 == DOWN => Self::DownRight,
            (d1, d2) => panic!("bad pair: {d1:?} {d2:?}"),
        }
    }

    fn from_obstructions(mut d1: DeltaLoc, mut d2: DeltaLoc) -> Self {
        // order by dc first so dr takes precedence
        // order is Up, Left, Right, Down, d1 is first
        if d1.dc > d2.dc {
            std::mem::swap(&mut d1, &mut d2);
        }
        if d1.dr > d2.dr {
            std::mem::swap(&mut d1, &mut d2);
        }

        match (d1, d2) {
            (d1, d2) if d1 == UP && d2 == LEFT => Self::DownRight,
            (d1, d2) if d1 == UP && d2 == RIGHT => Self::DownLeft,
            (d1, d2) if d1 == UP && d2 == DOWN => Self::Horizontal,
            (d1, d2) if d1 == LEFT && d2 == RIGHT => Self::Vertical,
            (d1, d2) if d1 == LEFT && d2 == DOWN => Self::UpRight,
            (d1, d2) if d1 == RIGHT && d2 == DOWN => Self::UpLeft,
            (d1, d2) => panic!("bad pair: {d1:?} {d2:?}"),
        }
    }

    fn score(&self, r: u64, c: u64) -> u64 {
        (1 + r + (1000 * c))
            * match self {
                Trace::Obstruction => 0,
                Trace::Unknown => 0,
                Trace::Vertical => 2,
                Trace::Horizontal => 3,
                Trace::UpLeft => 13,
                Trace::UpRight => 11,
                Trace::DownLeft => 7,
                Trace::DownRight => 5,
            }
    }

    fn walk_from(&self, dir: DeltaLoc) -> Option<DeltaLoc> {
        Some(match self {
            Trace::Vertical if dir == -UP => DOWN,
            Trace::Vertical if dir == -DOWN => UP,
            Trace::Horizontal if dir == -LEFT => RIGHT,
            Trace::Horizontal if dir == -RIGHT => LEFT,
            Trace::UpLeft if dir == -UP => LEFT,
            Trace::UpLeft if dir == -LEFT => UP,
            Trace::UpRight if dir == -UP => RIGHT,
            Trace::UpRight if dir == -RIGHT => UP,
            Trace::DownLeft if dir == -DOWN => LEFT,
            Trace::DownLeft if dir == -LEFT => DOWN,
            Trace::DownRight if dir == -DOWN => RIGHT,
            Trace::DownRight if dir == -RIGHT => DOWN,
            _ => return None,
        })
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Trace::Obstruction => "#",
                Trace::Unknown => ".",
                Trace::Vertical => "|",
                Trace::Horizontal => "-",
                Trace::UpLeft => "J",
                Trace::UpRight => "L",
                Trace::DownLeft => "7",
                Trace::DownRight => "F",
            }
        )
    }
}

fn partial_solve(g: &mut Grid<Trace>) {
    loop {
        let mut progress = false;

        for r in 0..g.h() {
            for c in 0..g.w() {
                if g.get(r, c) != Trace::Unknown {
                    continue;
                }

                let dirs = [LEFT, RIGHT, UP, DOWN];
                for (i, dir1) in dirs.iter().copied().enumerate() {
                    for dir2 in dirs[i + 1..].iter().copied() {
                        let loc1 = Loc::new(r, c) + dir1;
                        let cell1 = g.try_get(loc1.r, loc1.c).unwrap_or(Trace::Obstruction);
                        let loc2 = Loc::new(r, c) + dir2;
                        let cell2 = g.try_get(loc2.r, loc2.c).unwrap_or(Trace::Obstruction);

                        if cell1.connects_to(-dir1) && cell2.connects_to(-dir2) {
                            g.set(r, c, Trace::from_connections(dir1, dir2));
                            progress = true;
                        } else if cell1.disconnected_from(-dir1) && cell2.disconnected_from(-dir2) {
                            g.set(r, c, Trace::from_obstructions(dir1, dir2));
                            progress = true;
                        }
                    }
                }
            }
        }

        if !progress {
            return;
        }
    }
}

pub fn part1(input: String) -> u64 {
    let mut g = parse_grid_with(input, Trace::from_char);
    partial_solve(&mut g);
    g.iter()
        .with_coords()
        .map(|((r, c), t)| t.score(r as u64, c as u64))
        .sum()
}

fn loop_len(g: &Grid<Trace>, start: Loc) -> Option<usize> {
    let mut cur = start;
    let mut next_dir = cardinal_dirs()
        .find(|d| g.get(start.r, start.c).connects_to(*d))
        .unwrap();

    let mut steps = 0;

    loop {
        let next = cur + next_dir;
        let next_cell = g.get(next.r, next.c);
        next_dir = next_cell.walk_from(next_dir)?;
        cur = next;
        steps += 1;

        if cur == start {
            return Some(steps);
        }
    }
}

fn guess_cell(g: &Grid<Trace>, r: usize, c: usize, target_len: usize) -> Option<Trace> {
    let options = [
        Trace::Horizontal,
        Trace::Vertical,
        Trace::DownLeft,
        Trace::DownRight,
        Trace::UpLeft,
        Trace::UpRight,
    ];

    let valid_options = options
        .into_iter()
        .filter(|guess| {
            for d in cardinal_dirs() {
                let n = Loc::new(r, c) + d;
                let neighbor = g.try_get(n.r, n.c).unwrap_or(Trace::Obstruction);
                if (guess.connects_to(d) && neighbor.disconnected_from(-d))
                    || (guess.disconnected_from(d) && neighbor.connects_to(-d))
                {
                    return false;
                }
            }

            let mut parallel_universe = g.clone();
            parallel_universe.set(r, c, *guess);
            partial_solve(&mut parallel_universe);
            match loop_len(&parallel_universe, Loc::new(r, c)) {
                Some(len) => {
                    if len != target_len {
                        return false;
                    }
                }
                None => { /* no loop */ }
            }

            true
        })
        .collect_vec();

    (valid_options.len() == 1).then_some(valid_options[0])
}

pub fn part2(input: String) -> u64 {
    let mut g = parse_grid_with(input, Trace::from_char);
    partial_solve(&mut g);

    let target_len = g.iter().filter(|cell| **cell != Trace::Obstruction).count();

    loop {
        let mut progress = false;

        for r in 0..g.h() {
            for c in 0..g.w() {
                if g.get(r, c) == Trace::Unknown {
                    if let Some(only_option) = guess_cell(&g, r, c, target_len) {
                        progress = true;
                        g.set(r, c, only_option);
                        partial_solve(&mut g);
                    }
                }
            }
        }

        if !progress {
            break;
        }
    }

    // 0,1 is not blocked in test or real data
    assert_eq!(loop_len(&g, Loc { r: 0, c: 1 }), Some(target_len));

    g.iter()
        .with_coords()
        .map(|((r, c), t)| t.score(r as u64, c as u64))
        .sum()
}

aoc_test!(
    "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
    1853455,
    2663193,
);
