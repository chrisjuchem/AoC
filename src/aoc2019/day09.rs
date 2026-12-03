use crate::aoc2019::intcode::Program;

pub fn run_program(program: &str, input: Vec<i64>) -> Vec<i64> {
    let mut p = program.parse::<Program>().unwrap().with_input(input);

    let out = p.run().unwrap();
    Vec::from(out)
}

pub fn part1(input: String) -> i64 {
    let out = run_program(&input, vec![1]);
    assert_eq!(out.len(), 1);
    out[0]
}

pub fn part2(input: String) -> i64 {
    let out = run_program(&input, vec![2]);
    assert_eq!(out.len(), 1);
    out[0]
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_cloner() {
        assert_eq!(
            run_program(
                "109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99",
                vec![]
            ),
            vec![
                109, 1, 204, -1, 1001, 100, 1, 100, 1008, 100, 16, 101, 1006, 101, 0, 99
            ]
        )
    }
}
