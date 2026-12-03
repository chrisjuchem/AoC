use crate::aoc2019::intcode::Program;

fn run_program_with_single_input(program: &str, input: i64) -> i64 {
    let mut p = program.parse::<Program>().unwrap().with_input(vec![input]);

    let out = p.run().unwrap();
    out[out.len() - 1]
}

pub fn part1(input: String) -> i64 {
    run_program_with_single_input(&input, 1)
}

pub fn part2(input: String) -> i64 {
    run_program_with_single_input(&input, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_io() {
        let echo = "3,0,4,0,99";
        assert_eq!(run_program_with_single_input(echo, 1), 1);
        assert_eq!(run_program_with_single_input(echo, 67), 67);
        assert_eq!(run_program_with_single_input(echo, 1234), 1234);
    }

    #[test]
    fn test_branching() {
        let decide = "3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99";
        assert_eq!(run_program_with_single_input(decide, 0), 999);
        assert_eq!(run_program_with_single_input(decide, 7), 999);
        assert_eq!(run_program_with_single_input(decide, 8), 1000);
        assert_eq!(run_program_with_single_input(decide, 9), 1001);
        assert_eq!(run_program_with_single_input(decide, 42), 1001);
    }
}
