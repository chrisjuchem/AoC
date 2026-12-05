use crate::aoc2019::intcode::Program;

pub fn part1(input: String) -> u64 {
    let mut p = input.parse::<Program>().unwrap();
    let out = p.run().unwrap();

    out.iter()
        .array_chunks::<3>()
        .filter(|[_c, _r, tile]| **tile == 2)
        .count() as u64
}

// fn print_game(out: &PartialOutput, tiles: &mut HashMap<Loc, usize>) {
//     tiles.extend(
//         out.output()
//             .iter()
//             .array_chunks::<3>()
//             .map(|[c, r, tile]| (Loc::new(*r, *c), *tile as usize)),
//     );

//     let sprites = [" ", "#", "0", "_", "o", "."];
//     for r in 0..24 {
//         for c in 0..41 {
//             print!("{}", sprites[*tiles.get(&Loc::new(r, c)).unwrap_or(&5)]);
//         }
//         println!();
//     }
// }

pub fn part2(mut input: String) -> u64 {
    input.replace_first("1", "2");
    let mut p = input.parse::<Program>().unwrap();

    let mut out = p.run_with_input(&[]).unwrap();
    let mut paddle = out
        .output()
        .iter()
        .array_chunks::<3>()
        .filter_map(|[c, _r, tile]| (*tile == 3).then_some(*c))
        .next()
        .unwrap();
    // let mut tiles = HashMap::new();

    while !out.is_finished() {
        let ball = out
            .output()
            .iter()
            .array_chunks::<3>()
            .filter_map(|[c, _r, tile]| (*tile == 4).then_some(*c))
            .next()
            .unwrap();

        // println!("ball={ball} paddle={paddle}");
        // print_game(&out, &mut tiles);
        // std::io::stdin().read_line(&mut String::new());

        let input = if paddle < ball {
            1
        } else if paddle > ball {
            -1
        } else {
            0
        };

        paddle += input;
        out = p.run_with_input(&[input]).unwrap();
    }

    out.output()
        .iter()
        .array_chunks::<3>()
        .filter_map(|[c, _r, tile]| (*c == -1).then_some(*tile as u64))
        .next()
        .unwrap()
}
