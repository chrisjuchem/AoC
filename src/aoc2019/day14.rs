use std::collections::HashMap;

use crate::debug;
use crate::util::{SplitInto, aoc_test};

fn parse_ingredient(s: &str) -> (u64, &str) {
    let (n, name) = s.split_into(" ");
    let n = n.parse().unwrap();
    (n, name)
}

type Recipes<'a> = HashMap<&'a str, (u64, Vec<(u64, &'a str)>)>;
fn parse_recipes(input: &str) -> Recipes<'_> {
    let mut recipes = HashMap::new();

    for line in input.lines() {
        let (input, output) = line.split_into(" => ");
        let inputs = input.split(", ").map(parse_ingredient).collect::<Vec<_>>();
        let (quantity, target) = parse_ingredient(output);
        let None = recipes.insert(target, (quantity, inputs)) else {
            panic!("dup recipe");
        };
    }
    recipes
}

fn make_n_fuel(recipes: &Recipes, desired_fuel: u64) -> u64 {
    let mut leftovers = HashMap::new();

    let mut need = Vec::new();
    need.push((desired_fuel, "FUEL"));

    let mut ore_needed = 0;

    while !need.is_empty() {
        let (mut n, target) = need.pop().unwrap();
        debug!("Need {n} {target}");
        if target == "ORE" {
            ore_needed += n;
            continue;
        }

        // use leftovers if we have them
        let extra = leftovers.entry(target).or_insert(0);
        let taking = n.min(*extra);
        *extra -= taking;
        n -= taking;
        if taking > 0 {
            debug!("  Taking {taking} leftover {target}");
        }

        if n == 0 {
            continue;
        }
        debug!("  Still need {n} {target}");

        let (r_qty, recipe) = recipes.get(target).unwrap();
        let instances = (n + r_qty - 1) / r_qty;
        debug!("  Recipe {r_qty}x{instances}");

        for (i_qty, ingredient) in recipe {
            let need_qty = i_qty * instances;
            debug!("    Queue {need_qty} {ingredient}");
            need.push((need_qty, ingredient));
        }

        let l = (instances * r_qty) - n;
        if l > 0 {
            debug!("  Saving {l} leftover {target}");
            leftovers.insert(target, l);
        }
    }

    ore_needed
}

pub fn part1(input: String) -> u64 {
    make_n_fuel(&parse_recipes(&input), 1)
}

pub fn part2(input: String) -> u64 {
    let recipes = parse_recipes(&input);
    let threshold: u64 = 1000000000000;

    let ore_req_for_1 = make_n_fuel(&recipes, 1);
    let x = 2 * threshold / ore_req_for_1;
    let overshoot = make_n_fuel(&recipes, x);
    assert!(overshoot > threshold);

    let mut max_under_thresh = 1;
    let mut min_over_thresh = x;

    while min_over_thresh - max_under_thresh > 1 {
        let mid = (min_over_thresh + max_under_thresh) / 2;

        let attempt = make_n_fuel(&recipes, mid);

        if attempt > threshold {
            min_over_thresh = mid;
        } else {
            max_under_thresh = mid;
        }
    }

    max_under_thresh
}

aoc_test!(
    "171 ORE => 8 CNZTR
7 ZLQW, 3 BMBT, 9 XCVML, 26 XMNCP, 1 WPTQ, 2 MZWV, 1 RJRHP => 4 PLWSL
114 ORE => 4 BHXH
14 VRPVC => 6 BMBT
6 BHXH, 18 KTJDG, 12 WPTQ, 7 PLWSL, 31 FHTLT, 37 ZDVW => 1 FUEL
6 WPTQ, 2 BMBT, 8 ZLQW, 18 KTJDG, 1 XMNCP, 6 MZWV, 1 RJRHP => 6 FHTLT
15 XDBXC, 2 LTCX, 1 VRPVC => 6 ZLQW
13 WPTQ, 10 LTCX, 3 RJRHP, 14 XMNCP, 2 MZWV, 1 ZLQW => 1 ZDVW
5 BMBT => 4 WPTQ
189 ORE => 9 KTJDG
1 MZWV, 17 XDBXC, 3 XCVML => 2 XMNCP
12 VRPVC, 27 CNZTR => 2 XDBXC
15 KTJDG, 12 BHXH => 5 XCVML
3 BHXH, 2 VRPVC => 7 MZWV
121 ORE => 7 VRPVC
7 XCVML => 6 RJRHP
5 BHXH, 4 VRPVC => 5 LTCX",
    2210736,
    460664,
);
