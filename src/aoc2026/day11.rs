use std::sync::LazyLock;

use regex::Regex;

use crate::util::{CollectVec, aoc_test};

enum Op {
    Add(i64),
    Sub(i64),
}

enum Cond {
    Gt(i64),
    Lt(i64),
}

fn passes_cond(test: i64, cond: &Option<Cond>) -> bool {
    match cond {
        Some(Cond::Lt(n)) if test >= *n => false,
        Some(Cond::Gt(n)) if test <= *n => false,
        _ => true,
    }
}

struct Instr {
    op: Op,
    cond: Option<Cond>,
}

const INSTR_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("acc = (acc \\+ (?<add>-?\\d+)|(?<sub>-?\\d+) - acc)( if acc (?<conddir>[<>]) (?<condn>-?\\d+))?").unwrap()
});

impl Instr {
    fn from_line(line: &str) -> Self {
        let captures = INSTR_REGEX.captures(line).unwrap();

        let op = if let Some(add) = captures.name("add") {
            Op::Add(add.as_str().parse::<i64>().unwrap())
        } else if let Some(sub) = captures.name("sub") {
            Op::Sub(sub.as_str().parse::<i64>().unwrap())
        } else {
            panic!("no op")
        };

        let cond = captures
            .name("conddir")
            .map(|m| {
                if m.as_str() == ">" {
                    Cond::Gt
                } else {
                    Cond::Lt
                }
            })
            .map(|constructor| {
                constructor(
                    captures
                        .name("condn")
                        .map(|n| n.as_str().parse::<i64>().unwrap())
                        .unwrap(),
                )
            });

        Instr { op, cond }
    }

    fn run(&self, acc: i64) -> i64 {
        if !passes_cond(acc, &self.cond) {
            return acc;
        }

        match self.op {
            Op::Add(n) => acc.saturating_add(n),
            Op::Sub(n) => n.saturating_sub(acc),
        }
    }

    fn run_range(&self, input: Range) -> impl Iterator<Item = Option<Range>> {
        let (applied, unapplied) = match self.cond {
            Some(Cond::Gt(n)) => {
                if input.max <= n {
                    (None, Some(input))
                } else if input.min > n {
                    (Some(input), None)
                } else {
                    (
                        Some(Range {
                            min: n + 1,
                            ..input
                        }),
                        Some(Range { max: n, ..input }),
                    )
                }
            }
            Some(Cond::Lt(n)) => {
                if input.min >= n {
                    (None, Some(input))
                } else if input.max < n {
                    (Some(input), None)
                } else {
                    (
                        Some(Range {
                            max: n - 1,
                            ..input
                        }),
                        Some(Range { min: n, ..input }),
                    )
                }
            }
            None => (Some(input), None),
        };

        let out = [
            applied.map(|r| {
                let a = self.run(r.min);
                let b = self.run(r.max);
                Range {
                    min: a.min(b),
                    max: a.max(b),
                    copies: r.copies,
                }
            }),
            unapplied,
        ];

        out.into_iter()
    }
}

#[derive(Copy, Clone)]
struct Range {
    min: i64,
    max: i64,
    copies: u64,
}

impl core::fmt::Debug for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..={} x{}", self.min, self.max, self.copies)
    }
}

pub fn part1(input: String) -> u64 {
    let mut acc = 2026;

    for line in input.lines() {
        acc = Instr::from_line(line).run(acc);
    }

    acc as u64
}

pub fn part2(input: String) -> u64 {
    let mut ranges = vec![Range {
        min: i64::MIN,
        max: i64::MAX,
        copies: 1,
    }];

    for line in input.lines() {
        let i = Instr::from_line(line);

        ranges = ranges
            .into_iter()
            .flat_map(|r| i.run_range(r))
            .filter_map(|r| r)
            .collect_vec();

        ranges = dedup_ranges(ranges);
    }

    for r in ranges {
        if r.min <= 2026 && r.max >= 2026 {
            return r.copies;
        }
    }
    0
}

// fn count_in_range(ranges: &[Range]) -> u128 {
//     ranges
//         .into_iter()
//         .map(|r| {
//             println!("{r:?}");
//             ((r.max.abs_diff(r.min) + 1) * r.copies) as u128
//         })
//         .sum()
// }

fn dedup_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_by_key(|r| r.min);

    let mut deduped: Vec<Range> = vec![];
    deduped.push(ranges[0]);

    for r in ranges.into_iter().skip(1) {
        let last_idx = deduped.len() - 1;
        let mut prev = deduped.get_mut(last_idx);
        let prev_max = prev.as_ref().map(|r| r.max).unwrap_or(i64::MIN);

        if r.min > prev_max {
            deduped.push(r);
        } else {
            let prev_copies = prev.as_ref().unwrap().copies;
            if r.min > prev.as_mut().unwrap().min {
                prev.as_mut().unwrap().max = r.min - 1;
            } else {
                // must be equal since we sorted
                deduped.pop();
            }

            let middle_max = prev_max.min(r.max);
            let max_max = prev_max.max(r.max);

            deduped.push(Range {
                min: r.min,
                max: middle_max,
                copies: r.copies + prev_copies,
            });

            if max_max > middle_max {
                deduped.push(Range {
                    min: middle_max + 1,
                    max: max_max,
                    copies: if max_max == r.max {
                        r.copies
                    } else {
                        prev_copies
                    },
                });
            }
        }
    }

    deduped
}

aoc_test!(
    "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
    3545,
    40,
);
