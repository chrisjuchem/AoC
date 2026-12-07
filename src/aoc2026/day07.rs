use good_lp::{
    IntoAffineExpression, Solution, SolverModel, WithInitialSolution, constraint, variable,
};
use regex::Regex;
use std::collections::{HashMap, HashSet};

use crate::grid::{DeltaLoc, Loc};
use crate::util::aoc_test;
// BEGIN ATTEMPT 1

// #[derive(Debug, Clone, Copy)]
enum Point<'a> {
    At(Loc),
    Delta(DeltaLoc, &'a str),
    Between(&'a str, &'a str),
}

// fn parse_points<'a>(s: &'a str) -> HashMap<&'a str, Point<'a>> {
//     let at_re = Regex::new("(.*) is at (\\d+),(\\d+)").unwrap();
//     let from_re = Regex::new("(.*) is ([+-]\\d+),([+-]\\d+) from (.*)").unwrap();
//     let between_re = Regex::new("(.*) is between (.*) and (.*)").unwrap();

//     let mut map = HashMap::new();

//     for ln in s.lines() {
//         if let Some(caps) = at_re.captures(ln) {
//             let pt = caps.get(1).unwrap().as_str();
//             let r: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
//             let c: i64 = caps.get(3).unwrap().as_str().parse().unwrap();
//             map.insert(pt, Point::At(Loc::new(r, c)));
//         } else if let Some(caps) = from_re.captures(ln) {
//             let pt = caps.get(1).unwrap().as_str();
//             let dr: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
//             let dc: i64 = caps.get(3).unwrap().as_str().parse().unwrap();
//             let ref_pt = caps.get(4).unwrap().as_str();
//             map.insert(pt, Point::Delta(DeltaLoc::new(dr, dc), ref_pt));
//         } else if let Some(caps) = between_re.captures(ln) {
//             let pt = caps.get(1).unwrap().as_str();
//             let ref_a = caps.get(2).unwrap().as_str();
//             let ref_b = caps.get(3).unwrap().as_str();
//             map.insert(pt, Point::Between(ref_a, ref_b));
//         } else {
//             panic!("ln \"{ln}\" doesn't match");
//         }
//     }

//     map
// }

// fn get_pt<'a>(p: &'a str, map: &mut HashMap<&'a str, Point<'a>>) -> Option<Loc> {
//     println!("get {p}");
//     let loc = match *map.get(p)? {
//         Point::At(loc) => loc,
//         Point::Delta(delta_loc, ref_pt) => get_pt(ref_pt, map)? + delta_loc,
//         Point::Between(ref_a, ref_b) => {
//             let loc_a = get_pt(ref_a, map)?;
//             let loc_b = get_pt(ref_b, map)?;

//             Loc::new((loc_a.r + loc_b.r) / 2, (loc_a.c + loc_b.c) / 2)
//         }
//     };

//     println!("found {p}");

//     map.insert(p, Point::At(loc));
//     Some(loc)
// }
// END ATTEMPT 1

pub fn part1(input: String) -> String {
    // let mut map = parse_points_3(&input);
    // // let p = map["SHOVEL"];
    // let p = lookup("SHOVEL", &mut map, &mut Vec::new()).unwrap();
    // format!("{},{}", p.r, p.c)

    mk_lp_problem(&input, "SHOVEL")
}

//BEGIN ATTEMPT 2
// fn parse_points_2<'a>(s: &'a str) -> HashMap<&'a str, Loc> {
//     let at_re = Regex::new("(.*) is at (\\d+),(\\d+)").unwrap();
//     let from_re = Regex::new("(.*) is ([+-]\\d+),([+-]\\d+) from (.*)").unwrap();
//     let between_re = Regex::new("(.*) is between (.*) and (.*)").unwrap();

//     let mut map = HashMap::new();
//     let mut unknown_lines: Vec<&str> = s.lines().collect();
//     unknown_lines.sort();
//     let mut next_unknown_lines = Vec::new();

//     loop {
//         println!("outer1");
//         for ln in &unknown_lines {
//             if let Some(caps) = at_re.captures(ln) {
//                 let pt = caps.get(1).unwrap().as_str();
//                 let r: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
//                 let c: i64 = caps.get(3).unwrap().as_str().parse().unwrap();
//                 map.insert(pt, Loc::new(r, c));
//             } else if let Some(caps) = from_re.captures(ln) {
//                 let pt = caps.get(1).unwrap().as_str();
//                 let dr: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
//                 let dc: i64 = caps.get(3).unwrap().as_str().parse().unwrap();
//                 let ref_pt = caps.get(4).unwrap().as_str();

//                 if let Some(ref_loc) = map.get(ref_pt) {
//                     map.insert(pt, *ref_loc + DeltaLoc::new(dr, dc));
//                 } else if let Some(loc) = map.get(pt) {
//                     map.insert(ref_pt, *loc - DeltaLoc::new(dr, dc));
//                 } else {
//                     next_unknown_lines.push(*ln);
//                 }
//             } else if let Some(caps) = between_re.captures(ln) {
//                 let pt = caps.get(1).unwrap().as_str();
//                 let ref_a = caps.get(2).unwrap().as_str();
//                 let ref_b = caps.get(3).unwrap().as_str();

//                 let locs = (map.get(pt), map.get(ref_a), map.get(ref_b));
//                 println!("    {pt}, {ref_a}, {ref_b} = {locs:?}");

//                 match locs {
//                     (_, Some(loc_a), Some(loc_b)) => {
//                         map.insert(
//                             pt,
//                             Loc::new((loc_a.r + loc_b.r) / 2, (loc_a.c + loc_b.c) / 2),
//                         );
//                     }
//                     (Some(loc_mid), Some(loc_a), _) => {
//                         let d = *loc_mid - *loc_a;
//                         map.insert(ref_b, *loc_mid + d);
//                     }
//                     (Some(loc_mid), _, Some(loc_b)) => {
//                         let d = *loc_mid - *loc_b;
//                         map.insert(ref_a, *loc_mid + d);
//                     }
//                     _ => {
//                         next_unknown_lines.push(*ln);
//                     }
//                 }
//             } else {
//                 panic!("ln \"{ln}\" doesn't match");
//             }
//         }

//         if next_unknown_lines.len() == unknown_lines.len() {
//             println!("stucklines:\n{next_unknown_lines:#?}");
//             return map;
//         }
//         unknown_lines = next_unknown_lines;
//         next_unknown_lines = Vec::new();
//     }
// }
//END ATTEMPT 2

// BEGIN ATTEMPT 3
// fn lookup<'a>(
//     name: &'a str,
//     map: &mut HashMap<&'a str, Vec<Knowledge<'a>>>,
//     seen: &mut Vec<&'a str>,
// ) -> Option<Loc> {
//     {
//         let k = map.get_mut(name).unwrap();
//         if !k.is_empty()
//             && let Knowledge::At(at) = k[k.len() - 1]
//         {
//             println!("{seen:?} {name}: already at {at:?}");
//             return Some(at);
//         }
//     }
//     // if seen.contains(&name) {
//     //     println!("{seen:?} {name}: seen");
//     //     return None;
//     // }

//     seen.push(name);

//     let loc = loop {
//         let Some(k) = map.get_mut(name).unwrap().pop() else {
//             assert_eq!(seen.pop(), Some(name));
//             println!("{seen:?} {name}: exhauseted");
//             return None;
//         };
//         println!("{seen:?} {name}: testing {k:?}");
//         match k {
//             Knowledge::At(loc) => break loc,
//             Knowledge::Delta(delta, refr) => {
//                 if let Some(loc) = lookup(refr, map, seen) {
//                     break loc + delta;
//                 }
//             }
//             Knowledge::Between(a, b) => {
//                 if let Some(loc_a) = lookup(a, map, seen) {
//                     if let Some(loc_b) = lookup(b, map, seen) {
//                         break Loc::new((loc_a.r + loc_b.r) / 2, (loc_a.c + loc_b.c) / 2);
//                     }
//                 }
//             }
//             Knowledge::Mirrored(mid, other) => {
//                 if let Some(loc_mid) = lookup(mid, map, seen) {
//                     if let Some(loc_other) = lookup(other, map, seen) {
//                         let d = loc_mid - loc_other;
//                         break loc_mid + d;
//                     }
//                 }
//             }
//         }
//     };

//     println!("{seen:?} {name}: found at {loc:?}");
//     assert_eq!(seen.pop(), Some(name));
//     map.get_mut(name).unwrap().push(Knowledge::At(loc));
//     Some(loc)
// }

// #[derive(Debug, Clone, Copy)]
// enum Knowledge<'a> {
//     At(Loc),
//     Delta(DeltaLoc, &'a str),
//     Between(&'a str, &'a str),
//     Mirrored(&'a str, &'a str),
// }

// fn parse_points_3<'a>(s: &'a str) -> HashMap<&'a str, Vec<Knowledge<'a>>> {
//     let at_re = Regex::new("(.*) is at (\\d+),(\\d+)").unwrap();
//     let from_re = Regex::new("(.*) is ([+-]\\d+),([+-]\\d+) from (.*)").unwrap();
//     let between_re = Regex::new("(.*) is between (.*) and (.*)").unwrap();

//     let mut map = HashMap::new();

//     let mut add_knowledge = |name, know| map.entry(name).or_insert(Vec::new()).push(know);

//     for ln in s.lines() {
//         if let Some(caps) = at_re.captures(ln) {
//             let pt = caps.get(1).unwrap().as_str();
//             let r: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
//             let c: i64 = caps.get(3).unwrap().as_str().parse().unwrap();

//             add_knowledge(pt, Knowledge::At(Loc::new(r, c)));
//         } else if let Some(caps) = from_re.captures(ln) {
//             let pt = caps.get(1).unwrap().as_str();
//             let dr: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
//             let dc: i64 = caps.get(3).unwrap().as_str().parse().unwrap();
//             let delta = DeltaLoc::new(dr, dc);
//             let ref_pt = caps.get(4).unwrap().as_str();

//             add_knowledge(pt, Knowledge::Delta(delta, ref_pt));
//             add_knowledge(ref_pt, Knowledge::Delta(delta * -1, pt));
//         } else if let Some(caps) = between_re.captures(ln) {
//             let pt = caps.get(1).unwrap().as_str();
//             let ref_a = caps.get(2).unwrap().as_str();
//             let ref_b = caps.get(3).unwrap().as_str();

//             add_knowledge(pt, Knowledge::Between(ref_a, ref_b));
//             add_knowledge(ref_a, Knowledge::Mirrored(pt, ref_b));
//             add_knowledge(ref_b, Knowledge::Mirrored(pt, ref_a));
//         } else {
//             panic!("ln \"{ln}\" doesn't match");
//         }
//     }

//     map
// }

//END ATTEMPT 3

fn mk_lp_problem(s: &str, target: &str) -> String {
    let at_re = Regex::new("(.*) is at (\\d+),(\\d+)").unwrap();
    let from_re = Regex::new("(.*) is ([+-]\\d+),([+-]\\d+) from (.*)").unwrap();
    let between_re = Regex::new("(.*) is between (.*) and (.*)").unwrap();

    let mut pts = Vec::new();
    let mut names = HashSet::new();

    for ln in s.lines() {
        if let Some(caps) = at_re.captures(ln) {
            let pt = caps.get(1).unwrap().as_str();
            let r: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
            let c: i64 = caps.get(3).unwrap().as_str().parse().unwrap();

            pts.push((pt, Point::At(Loc::new(r, c))));
            names.insert(pt);
        } else if let Some(caps) = from_re.captures(ln) {
            let pt = caps.get(1).unwrap().as_str();
            let dr: i64 = caps.get(2).unwrap().as_str().parse().unwrap();
            let dc: i64 = caps.get(3).unwrap().as_str().parse().unwrap();
            let delta = DeltaLoc::new(dr, dc);
            let ref_pt = caps.get(4).unwrap().as_str();

            pts.push((pt, Point::Delta(delta, ref_pt)));
            names.insert(pt);
            names.insert(ref_pt);
        } else if let Some(caps) = between_re.captures(ln) {
            let pt = caps.get(1).unwrap().as_str();
            let ref_a = caps.get(2).unwrap().as_str();
            let ref_b = caps.get(3).unwrap().as_str();

            pts.push((pt, Point::Between(ref_a, ref_b)));
            names.insert(pt);
            names.insert(ref_a);
            names.insert(ref_b);
        } else {
            panic!("ln \"{ln}\" doesn't match");
        }
    }

    let mut problem_vars = good_lp::variables!();
    let vars = names
        .into_iter()
        .map(|name| {
            (
                name,
                (
                    problem_vars.add(variable().integer()),
                    problem_vars.add(variable().integer()),
                ),
            )
        })
        .collect::<HashMap<_, _>>();

    let mut problem = problem_vars
        .minimise(vars[target].0)
        .using(good_lp::solvers::microlp::microlp)
        .with_initial_solution(
            pts.iter()
                .filter_map(|(n, pt)| match pt {
                    Point::At(loc) => {
                        let (v_r, v_c) = vars[n];
                        Some([(v_r, loc.r as f64), (v_c, loc.c as f64)])
                    }
                    _ => None,
                })
                .flatten(),
        );

    for (name, p) in pts {
        match p {
            Point::At(loc) => {
                // println!("{name} @ {loc:?}");
                let (v_r, v_c) = vars[name];
                problem = problem.with_all([
                    constraint!(v_r >= loc.r as i32),
                    constraint!(v_r <= loc.r as i32),
                    constraint!(v_c <= loc.c as i32),
                    constraint!(v_c >= loc.c as i32),
                ]);
            }
            Point::Delta(delta, ref_pt) => {
                // println!("{name} = {ref_pt} + {delta:?}");
                let (v_r, v_c) = vars[name];
                let (v_r_ref, v_c_ref) = vars[ref_pt];
                problem = problem.with_all([
                    v_r.into_expression().eq(v_r_ref + delta.dr as i32),
                    v_c.into_expression().eq(v_c_ref + delta.dc as i32),
                ]);
            }
            Point::Between(a, b) => {
                let (v_r, v_c) = vars[name];
                let (v_r_a, v_c_a) = vars[a];
                let (v_r_b, v_c_b) = vars[b];
                problem = problem.with((v_r - v_r_a).eq(v_r_b - v_r));
                problem = problem.with((v_c - v_c_a).eq(v_c_b - v_c));
            }
        }
    }

    let sol = problem.solve().unwrap();

    format!(
        "{},{}",
        sol.value(vars[target].0),
        sol.value(vars[target].1)
    )
}

pub fn part2(input: String) -> String {
    mk_lp_problem(&input, "X")

    // let p = map["X"];
    // let p = lookup("X", &mut map, &mut Vec::new()).unwrap();
    // return format!("{},{}", p.r, p.c);

    // let keys = map.keys().copied().collect::<Vec<_>>();

    // let pts = keys
    //     .into_iter()
    //     .filter_map(|k| Some((get_pt(k, &mut map)?, k)))
    //     .collect::<HashMap<_, _>>();

    // let (min, max) = bounds(pts.keys());

    // for (p1, n1) in pts.iter() {
    //     for (p2, n2) in pts.iter() {
    //         if p1 == p2 {
    //             continue;
    //         }
    //         if p1.r - p2.r == p1.c - p2.c {
    //             println!("fw {n1}={p1:?}, {n2}={p2:?}");
    //         }
    //     }
    // }
    // for (p1, n1) in pts.iter() {
    //     for (p2, n2) in pts.iter() {
    //         if p1 == p2 {
    //             continue;
    //         }
    //         if p1.r - p2.r == p2.c - p1.c {
    //             println!("bw {n1}={p1:?}, {n2}={p2:?}");
    //         }
    //     }
    // }

    // for r in min.r..=max.r {
    //     for c in min.c..=max.c {
    //         if pts.get(&Loc { r, c }).is_some() {
    //             // print!("#");
    //             println!("{:?}", Loc { r, c });
    //         } else {
    //             // print!(".")
    //         }
    //     }
    // }

    // String::new()
}

aoc_test!(
    "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
Z is at 1234,5678
Z is between X and Y
X is +10,+10 from Y",
    String::from("10185,13797"),
    String::from("1239,5683"),
);
// A 10606,13707
// B 10623,13546
// E 10379,13888
// D
