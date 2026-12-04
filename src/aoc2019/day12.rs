use regex::Regex;

use crate::util::{aoc_test, test_val};

#[derive(Clone, PartialEq, Eq)]
struct Moon {
    x: i64,
    y: i64,
    z: i64,
    dx: i64,
    dy: i64,
    dz: i64,
}

fn x(m: &mut Moon) -> (&mut i64, &mut i64) {
    (&mut m.x, &mut m.dx)
}
fn y(m: &mut Moon) -> (&mut i64, &mut i64) {
    (&mut m.y, &mut m.dy)
}
fn z(m: &mut Moon) -> (&mut i64, &mut i64) {
    (&mut m.z, &mut m.dz)
}

fn get_moons(input: String) -> Vec<Moon> {
    let moon_re = Regex::new("<x=(-?\\d+), y=(-?\\d+), z=(-?\\d+)>").unwrap();

    let moons = input
        .lines()
        .map(|l| {
            let caps = moon_re.captures(l).unwrap();

            Moon {
                x: caps.get(1).unwrap().as_str().parse().unwrap(),
                y: caps.get(2).unwrap().as_str().parse().unwrap(),
                z: caps.get(3).unwrap().as_str().parse().unwrap(),
                dx: 0,
                dy: 0,
                dz: 0,
            }
        })
        .collect::<Vec<_>>();
    moons
}

pub fn part1(input: String) -> u64 {
    test_val!(steps, 10, 1000);

    let mut moons = get_moons(input);

    for _ in 0..steps {
        // update velocities from gravity
        for a in 0..moons.len() {
            for b in a + 1..moons.len() {
                for acc in [x, y, z] {
                    let [moon_a, moon_b] = moons.get_disjoint_mut([a, b]).unwrap();
                    let (a_pos, a_vel) = acc(moon_a);
                    let (b_pos, b_vel) = acc(moon_b);

                    if a_pos > b_pos {
                        *a_vel -= 1;
                        *b_vel += 1;
                    } else if b_pos > a_pos {
                        *a_vel += 1;
                        *b_vel -= 1;
                    }
                }
            }
        }

        // update positions
        for m in moons.iter_mut() {
            for acc in [x, y, z] {
                let (pos, vel) = acc(m);
                *pos += *vel;
            }
        }
    }

    moons
        .iter()
        .map(|m| {
            ((m.x.abs() + m.y.abs() + m.z.abs()) * (m.dx.abs() + m.dy.abs() + m.dz.abs())) as u64
        })
        .sum()
}

pub fn part2(input: String) -> u64 {
    let mut moons = get_moons(input);
    let init = moons.clone();

    let periods = [x, y, z].map(|acc| {
        let mut i = 0;
        loop {
            // update velocities from gravity
            for a in 0..moons.len() {
                for b in a + 1..moons.len() {
                    let [moon_a, moon_b] = moons.get_disjoint_mut([a, b]).unwrap();
                    let (a_pos, a_vel) = acc(moon_a);
                    let (b_pos, b_vel) = acc(moon_b);

                    if a_pos > b_pos {
                        *a_vel -= 1;
                        *b_vel += 1;
                    } else if b_pos > a_pos {
                        *a_vel += 1;
                        *b_vel -= 1;
                    }
                }
            }

            // update positions
            for m in moons.iter_mut() {
                let (pos, vel) = acc(m);
                *pos += *vel;
            }

            i += 1;
            if moons == init {
                break;
            }
        }
        i
    });

    periods
        .into_iter()
        .reduce(|a, b| num::integer::lcm(a, b))
        .unwrap()
}

aoc_test!(
    "<x=-1, y=0, z=2>
<x=2, y=-10, z=-7>
<x=4, y=-8, z=8>
<x=3, y=5, z=-1>",
    179,
    2772,
);
