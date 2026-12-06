use std::fmt::{Display, Write};

use super::*;

struct InstrBytes<'a>(&'a [i64]);

impl<'a> Display for InstrBytes<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut buf = String::new();

        let argn = self.0[1..].len();
        write!(buf, "{:>5}", format!("{:0argn$}", self.0[0]))?;
        for arg in &self.0[1..] {
            write!(buf, ", {arg}")?;
        }
        f.pad(&buf)?;
        Ok(())
    }
}

// for day 25
const INSTR_BLK_STARTS: &[usize] = &[0, 1234, 1424];

pub fn disassemble(p: &Program) {
    for i in 0..INSTR_BLK_STARTS.len() - 1 {
        disassemble_block(
            &p.data[INSTR_BLK_STARTS[i]..INSTR_BLK_STARTS[i + 1]],
            INSTR_BLK_STARTS[i],
        );
    }
    let last = INSTR_BLK_STARTS[INSTR_BLK_STARTS.len() - 1];
    disassemble_block(&p.data[last..], last);
}

pub fn disassemble_block(data: &[i64], off: usize) {
    let mut idx = 0;

    macro_rules! next {
        () => {{
            let b = data.get(idx);
            idx += 1;
            b
        }};
    }

    fn arg(a: i64, modes: &mut i64) -> String {
        let mode = *modes % 10;
        *modes = *modes / 10;

        match ParamMode::try_from(mode).unwrap() {
            ParamMode::Position => format!("@{a}"),
            ParamMode::Immediate => format!("{a}"),
            ParamMode::Relative => format!("B{a:+}"),
        }
    }

    let mut i = loop {
        let instr_start = idx;

        let Some(code) = next!() else {
            break instr_start;
        };
        let Ok(op) = OpCode::try_from(code % 100) else {
            break instr_start;
        };
        let mut modes = &mut (code / 100);

        let instr = match op {
            OpCode::Add => {
                let Some(a) = next!() else { break instr_start };
                let Some(b) = next!() else { break instr_start };
                let Some(c) = next!() else { break instr_start };
                format!(
                    "ADD {} + {} -> {}",
                    arg(*a, &mut modes),
                    arg(*b, &mut modes),
                    arg(*c, &mut modes),
                )
            }
            OpCode::Mul => {
                let Some(a) = next!() else { break instr_start };
                let Some(b) = next!() else { break instr_start };
                let Some(c) = next!() else { break instr_start };
                format!(
                    "MUL {} * {} -> {}",
                    arg(*a, &mut modes),
                    arg(*b, &mut modes),
                    arg(*c, &mut modes),
                )
            }
            OpCode::ReadInput => {
                let Some(a) = next!() else { break instr_start };
                format!("INP -> {}", arg(*a, &mut modes))
            }
            OpCode::WriteOutput => {
                let Some(a) = next!() else { break instr_start };
                format!("OTP <- {}", arg(*a, &mut modes))
            }
            OpCode::JumpIfTrue => {
                let Some(a) = next!() else { break instr_start };
                let Some(b) = next!() else { break instr_start };
                format!("JNZ {} -> {}", arg(*a, &mut modes), arg(*b, &mut modes))
            }
            OpCode::JumpIfFalse => {
                let Some(a) = next!() else { break instr_start };
                let Some(b) = next!() else { break instr_start };
                format!("JZ  {} -> {}", arg(*a, &mut modes), arg(*b, &mut modes))
            }
            OpCode::LessThan => {
                let Some(a) = next!() else { break instr_start };
                let Some(b) = next!() else { break instr_start };
                let Some(c) = next!() else { break instr_start };
                format!(
                    "LT  {} < {} -> {}",
                    arg(*a, &mut modes),
                    arg(*b, &mut modes),
                    arg(*c, &mut modes),
                )
            }
            OpCode::Equals => {
                let Some(a) = next!() else { break instr_start };
                let Some(b) = next!() else { break instr_start };
                let Some(c) = next!() else { break instr_start };
                format!(
                    "EQ  {} == {} -> {}",
                    arg(*a, &mut modes),
                    arg(*b, &mut modes),
                    arg(*c, &mut modes),
                )
            }
            OpCode::AdjustRelativeBase => {
                let Some(a) = next!() else { break instr_start };
                format!("ARB {}", arg(*a, &mut modes))
            }
            OpCode::Halt => {
                format!("HLT")
            }
        };

        let instr_end = idx;

        println!(
            "{:04}: {:<20} {}",
            instr_start + off,
            InstrBytes(&data[instr_start..instr_end]),
            instr,
        );
    };

    println!();
    while i < data.len() {
        let end = data.len().min((i + 8) & 0xFFFFFFF8);

        println!("{:04}: {:?}", i + off, &data[i..end]);
        i = end;
    }
    println!();
}
