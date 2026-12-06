use std::sync::LazyLock;

use regex::Regex;

use crate::aoc2019::intcode::Program;
use crate::aoc2019::intcode::ProgramError::MissingInput;
use crate::aoc2019::intcode::disassembler::disassemble;

fn command(p: &mut Program, input: &str) -> String {
    print!("{input}");
    p.add_ascii_input(input);

    match p.run() {
        Err(MissingInput) => {
            let out = p.drain_ascii_ouput();
            println!("{out}");
            out
        }
        Err(e) => panic!("{e:?}"),
        Ok(_) => {
            let out = p.drain_ascii_ouput();
            println!("{out}");
            panic!("Program terminated.");
        }
    }
}

#[derive(Debug)]
struct State {
    room: String,
    doors: Vec<String>,
    items: Vec<String>,
}

const NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new("== (.*) ==").unwrap());
const DOORS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("Doors here lead:\n(- (.*)\n)+").unwrap());
const ITEMS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new("Items here:\n(- (.*)\n)+").unwrap());
const BULLET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new("- (.*)\n").unwrap());

fn parse_state(state: String) -> State {
    let room = NAME_RE
        .captures(&state)
        .unwrap()
        .get(1)
        .unwrap()
        .as_str()
        .into();

    let doors = BULLET_RE
        .captures_iter(DOORS_RE.find(&state).map(|m| m.as_str()).unwrap_or(""))
        .map(|m| m.get(1).unwrap().as_str().into())
        .collect();
    let items = BULLET_RE
        .captures_iter(ITEMS_RE.find(&state).map(|m| m.as_str()).unwrap_or(""))
        .map(|m| m.get(1).unwrap().as_str().into())
        .collect();

    State { room, doors, items }
}

fn choose_dir(prev: &str, doors: &[String]) -> &'static str {
    let choices = match prev {
        //refer right turns
        "north" => ["east", "north", "west", "south"],
        "east" => ["south", "east", "north", "west"],
        "south" => ["west", "south", "east", "north"],
        "west" => ["north", "west", "south", "east"],
        other => panic!("invalid dir: {other}"),
    };

    for c in choices {
        if doors.iter().any(|s| s == c) {
            return c;
        }
    }
    panic!("no door available");
}

fn pickup_all(p: &mut Program, items: &[String]) {
    let banned = &[
        "giant electromagnet",
        "escape pod",
        "molten lava",
        "photons",
        "infinite loop",
    ];

    for i in items {
        if !banned.contains(&&**i) {
            command(p, &format!("take {i}\n"));
        }
    }
}

fn holding(p: &mut Program) -> Vec<String> {
    BULLET_RE
        .captures_iter(&command(p, "inv\n"))
        .map(|m| m.get(1).unwrap().as_str().into())
        .collect()
}

pub fn part1(input: String) -> i64 {
    let mut p = input.parse::<Program>().unwrap();

    let mut prev_dir = "north";

    let mut state = parse_state(command(&mut p, ""));

    loop {
        pickup_all(&mut p, &state.items);
        prev_dir = choose_dir(prev_dir, &state.doors);
        state = parse_state(command(&mut p, &format!("{prev_dir}\n")));

        if state.room == "Security Checkpoint" {
            if holding(&mut p).len() == 8 {
                break;
            }
        }
    }

    let all = holding(&mut p);

    for n in 0..256 {
        for item in holding(&mut p) {
            command(&mut p, &format!("drop {item}\n"));
        }

        println!("TEST {n}");

        for i in 0..8 {
            if n & (1 << i) != 0 {
                command(&mut p, &format!("take {}\n", all[i]));
            }
        }

        if !command(&mut p, "south\n").contains("ejected back") {
            break;
        }
    }
    0
}

// damn, its encryted
// fn strings(input: String) {
//     let nums: Vec<i64> = input
//         .trim()
//         .split(",")
//         .map(str::parse)
//         .collect::<Result<_, _>>()
//         .unwrap();

//     let mut printing = true;

//     for n in nums {
//         if (32..=126).contains(&n) {
//             print!("{}", n as u8 as char);
//             printing = true;
//         } else {
//             if printing {
//                 println!();
//                 printing = false;
//             }
//         }
//     }
// }

pub fn part2(input: String) -> u64 {
    let mut p = input.parse::<Program>().unwrap();

    disassemble(&p);

    p.run_interactive().unwrap();
    0
}
