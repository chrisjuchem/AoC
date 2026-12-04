use crate::util::aoc_test;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bit {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl Bit {
    fn from_char(c: char) -> Option<Self> {
        Some(match c {
            'r' => Bit::Red,
            'o' => Bit::Orange,
            'y' => Bit::Yellow,
            'g' => Bit::Green,
            'b' => Bit::Blue,
            'v' => Bit::Violet,
            '?' => Bit::Unknown,
            _ => return None,
        })
    }
}

fn check_pattern(reference: &[Bit], len: usize) -> bool {
    let mut pattern = vec![Bit::Unknown; len];

    for chunk in reference.chunks(len) {
        for pair in pattern.iter_mut().zip(chunk) {
            match pair {
                // refernce matches or does not restrict pattern
                (p, r) if p == r || *r == Bit::Unknown => continue,
                // refernce informs pattern
                (p @ Bit::Unknown, r) => *p = *r,
                // refernce does not match pattern
                _ => return false,
            }
        }
    }

    true
}

fn find_pattern_len(reference: &[Bit]) -> usize {
    for n in 1..reference.len() {
        if check_pattern(reference, n) {
            return n;
        }
    }

    reference.len()
}

fn parse_barcode(line: &str) -> Vec<Bit> {
    line.chars()
        .filter_map(Bit::from_char)
        .collect::<Vec<Bit>>()
}

pub fn part1(input: String) -> u64 {
    input
        .lines()
        .map(|line| find_pattern_len(&parse_barcode(line)) as u64)
        .sum()
}

pub fn part2(input: String) -> u64 {
    find_pattern_len(&parse_barcode(&input)) as u64
}

aoc_test!(
    "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
    16,
    "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
    16,
);
