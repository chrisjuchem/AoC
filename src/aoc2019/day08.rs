pub fn part1(input: String) -> u64 {
    let layers = input.chars().array_chunks::<{ 25 * 6 }>();

    let l = layers
        .min_by_key(|layer| layer.iter().filter(|c| **c == '0').count())
        .unwrap();
    (l.iter().filter(|c| **c == '1').count() * l.iter().filter(|c| **c == '2').count()) as u64
}

pub fn part2(input: String) -> u64 {
    let layers = input
        .chars()
        .array_chunks::<{ 25 * 6 }>()
        .collect::<Vec<_>>();
    for r in 0..6 {
        for c in 0..25 {
            for d in 0.. {
                let px = layers[d][r * 25 + c];
                if px != '2' {
                    print!("{}", if px == '1' { '#' } else { '.' });
                    break;
                }
            }
        }
        println!();
    }
    0
}
