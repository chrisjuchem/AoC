use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::util::aoc_test;

#[derive(Debug)]
enum Btn {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Backspace,
}

const REPLACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new("\\[(\\d)->(\\d)\\]").unwrap());
const OTHER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new("\\[([*/]?)(\\d+)\\]").unwrap());

impl Btn {
    fn from_str(s: &str) -> Self {
        if s == "[bksp]" {
            return Self::Backspace;
        } else if s == "[oct]" {
            return Self::Oct;
        }

        if let Some(mtch) = REPLACE_RE.captures(s) {
            return Self::Replace(
                mtch.get(1).unwrap().as_str().parse().unwrap(),
                mtch.get(2).unwrap().as_str().parse().unwrap(),
            );
        }

        if let Some(mtch) = OTHER_RE.captures(s) {
            let num = mtch.get(2).unwrap().as_str().parse().unwrap();
            match mtch.get(1).unwrap().as_str() {
                "" => return Self::Append(num),
                "*" => return Self::Mul(num),
                "/" => return Self::Div(num),
                _ => {}
            };
        }

        panic!("unknown btn: {s}");
    }

    fn apply(&self, orig: u64) -> u64 {
        match self {
            Btn::Append(n) => orig * 10 + n,
            Btn::Mul(n) => orig * n,
            Btn::Div(n) => orig / n,
            Btn::Replace(a, b) => {
                if *a == orig {
                    return *b;
                }

                let mut out = 0;
                let mut place = 1;
                while orig >= place {
                    let mut digit = (orig % (10 * place)) / place;
                    if digit == *a {
                        digit = *b;
                    }
                    out += digit * place;

                    place *= 10;
                }
                out
            }
            Btn::Oct => {
                let mut out = 0;
                let mut in_place = 1;
                let mut out_place = 1;
                while orig >= in_place / 8 {
                    let digit = (orig % (8 * in_place)) / in_place;
                    out += digit * out_place;

                    out_place *= 10;
                    in_place *= 8;
                }
                out
            }
            Btn::Backspace => orig / 10,
        }
    }
}

pub fn part1(input: String) -> u64 {
    let buttons = input.split(" ").map(Btn::from_str).collect::<Vec<_>>();

    let mut reachable = HashSet::<u64>::new();
    for a in &buttons {
        for b in &buttons {
            for c in &buttons {
                let aa = a.apply(0);
                let bb = b.apply(aa);
                let cc = c.apply(bb);

                reachable.insert(cc);
            }
        }
    }

    reachable.into_iter().sum()
}

fn find_reachable(from: u64, btns: &[Btn], reachable: &mut HashSet<u64>) {
    if reachable.insert(from) {
        for b in btns {
            let next = b.apply(from);
            if next < 10000 {
                find_reachable(next, btns, reachable);
            }
        }
    }
}

pub fn part2(input: String) -> u64 {
    let buttons = input.split(" ").map(Btn::from_str).collect::<Vec<_>>();
    let mut reachable = HashSet::<u64>::new();
    find_reachable(0, &buttons, &mut reachable);
    reachable.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use crate::aoc2026::day05::Btn;

    #[test]
    fn test_replace() {
        assert_eq!(Btn::Replace(2, 6).apply(123452789), 163456789);
        assert_eq!(Btn::Replace(0, 6).apply(0), 6);
        assert_eq!(Btn::Replace(0, 6).apply(078), 78);
        assert_eq!(Btn::Replace(1, 4).apply(100), 400);
    }
    #[test]
    fn test_oct() {
        assert_eq!(Btn::Oct.apply(123), 173);
        assert_eq!(Btn::Oct.apply(173), 255);
    }
}

aoc_test!("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268, 35332647,);
