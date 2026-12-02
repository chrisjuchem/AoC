fn idx(c: char) -> u64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected char in input"),
    }
}

pub fn part1(input: String) -> u64 {
    let mut dist = 0;
    let mut cur = 0;

    for next in input.trim().chars() {
        let n = idx(next);
        dist += (n + 5 - cur) % 6 + 1;
        cur = n;
    }

    dist
}

pub fn part2(input: String) -> u64 {
    let mut chars = input.trim().chars().collect::<Vec<_>>();

    // preferred order: r v b g y o
    chars.sort_unstable_by_key(|c| match idx(*c) {
        0 => 0,
        n => 6 - n,
    });

    let new = chars.into_iter().collect();
    part1(new)
}

mod tests {
    #[test]
    fn part1_a() {
        assert_eq!(super::part1("roygbv".into()), 11);
    }

    #[test]
    fn part1_b() {
        assert_eq!(super::part1("vbgyor".into()), 30);
    }

    #[test]
    fn part1_c() {
        assert_eq!(super::part1("vvvvvv".into()), 35);
    }

    #[test]
    fn part2_a() {
        assert_eq!(super::part2("vrvbvg".into()), 33);
    }

    #[test]
    fn part2_b() {
        assert_eq!(super::part2("groovyyoyo".into()), 55);
    }

    #[test]
    fn part2_c() {
        assert_eq!(super::part2("roygbvroygbvroygbv".into()), 103);
    }
}
