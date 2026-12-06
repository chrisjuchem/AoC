use crate::aoc2019::intcode::ProgramError::{
    BadAddr, BadOpcode, BadParamMode, MissingInput, WriteToImm,
};
use std::collections::{HashMap, VecDeque};
use std::convert::{TryFrom, TryInto};
use std::fmt::Debug;
use std::ops::Deref;
use std::str::FromStr;

#[path = "disassembler.rs"]
pub mod disassembler;

pub enum ParamMode {
    Position,
    Immediate,
    Relative,
}

impl TryFrom<i64> for ParamMode {
    type Error = ProgramError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => ParamMode::Position,
            1 => ParamMode::Immediate,
            2 => ParamMode::Relative,
            _ => return Err(BadParamMode(value)),
        })
    }
}

enum Value<'a> {
    Ref(&'a mut i64),
    Imm(i64),
}
impl Deref for Value<'_> {
    type Target = i64;

    fn deref(&self) -> &Self::Target {
        match self {
            Value::Ref(r) => r,
            Value::Imm(i) => i,
        }
    }
}
impl Value<'_> {
    fn write(&mut self, val: i64) -> R<()> {
        match self {
            Value::Ref(r) => {
                **r = val;
                Ok(())
            }
            Value::Imm(_) => Err(WriteToImm),
        }
    }
}

pub enum OpCode {
    Add,
    Mul,
    ReadInput,
    WriteOutput,
    JumpIfTrue,
    JumpIfFalse,
    LessThan,
    Equals,
    AdjustRelativeBase,
    Halt,
}

impl TryFrom<i64> for OpCode {
    type Error = ProgramError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Ok(match value {
            1 => OpCode::Add,
            2 => OpCode::Mul,
            3 => OpCode::ReadInput,
            4 => OpCode::WriteOutput,
            5 => OpCode::JumpIfTrue,
            6 => OpCode::JumpIfFalse,
            7 => OpCode::LessThan,
            8 => OpCode::Equals,
            9 => OpCode::AdjustRelativeBase,
            99 => OpCode::Halt,
            _ => return Err(BadOpcode(value)),
        })
    }
}

#[derive(Debug, Clone)]
pub struct Program {
    pc: usize,
    data: Vec<i64>,
    other_data: HashMap<usize, i64>,
    input: VecDeque<i64>,
    output: Vec<i64>,
    relative_base: i64,
    interactive: bool,
}

impl FromStr for Program {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.trim()
            .split(",")
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|_| ())
            .map(Program::new)
    }
}

impl Program {
    fn new(data: Vec<i64>) -> Self {
        Self {
            pc: 0,
            data,
            other_data: HashMap::new(),
            input: VecDeque::new(),
            output: vec![],
            relative_base: 0,
            interactive: false,
        }
    }

    pub fn with_input(mut self, input: Vec<i64>) -> Self {
        self.input = VecDeque::from(input);
        self
    }

    pub fn add_ascii_input(&mut self, input: &str) {
        self.input
            .extend(input.chars().into_iter().map(|c| c as i64));
    }
    pub fn add_input(&mut self, input: &[i64]) {
        self.input.extend(input);
    }

    pub fn drain_ascii_ouput(&mut self) -> String {
        self.output
            .drain(..)
            .map(|c| {
                if (0..128).contains(&c) {
                    c as u8 as char
                } else {
                    panic!("drain non-ascii")
                }
            })
            .collect()
    }
    pub fn drain_ouput(&mut self) -> Vec<i64> {
        self.output.drain(..).collect()
    }

    fn read(&mut self, code: &mut i64) -> R<Value<'_>> {
        self.pc += 1;
        let mode = *code % 10;
        *code = *code / 10;

        let val = self.get(self.pc - 1)?;

        Ok(match ParamMode::try_from(mode).unwrap() {
            ParamMode::Position => Value::Ref(self.get_mut(val)?),
            ParamMode::Immediate => Value::Imm(val),
            ParamMode::Relative => Value::Ref(self.get_mut(self.relative_base + val)?),
        })
    }

    fn get_input(&mut self) -> R<i64> {
        if self.interactive && self.input.is_empty() {
            let mut line = String::new();
            std::io::stdin().read_line(&mut line).unwrap();
            self.add_ascii_input(&line);
        }

        self.input.pop_front().ok_or_else(|| {
            // rollback instruction read so retry succeed
            self.pc -= 1;
            MissingInput
        })
    }

    fn send_output(&mut self, n: i64) {
        if self.interactive && (0..128).contains(&n) {
            print!("{}", n as u8 as char)
        } else {
            self.output.push(n);
        }
    }

    pub fn step(&mut self) -> R<StepResult> {
        let code = *self.read(&mut 1)?;
        let op = OpCode::try_from(code % 100)?;
        let modes = &mut (code / 100);

        match op {
            OpCode::Add => {
                let a = *self.read(modes)?;
                let b = *self.read(modes)?;
                self.read(modes)?.write(a + b)?;
            }
            OpCode::Mul => {
                let a = *self.read(modes)?;
                let b = *self.read(modes)?;
                self.read(modes)?.write(a * b)?;
            }
            OpCode::ReadInput => {
                let val = self.get_input()?;
                let mut x = self.read(modes)?;
                x.write(val)?;
            }
            OpCode::WriteOutput => {
                let x = *self.read(modes)?;
                self.send_output(x);
            }
            OpCode::JumpIfTrue => {
                let val = *self.read(modes)?;
                let addr = *self.read(modes)?;
                if val != 0 {
                    self.pc = usize::try_from(addr).or(Err(BadAddr))?;
                }
            }
            OpCode::JumpIfFalse => {
                let val = *self.read(modes)?;
                let addr = *self.read(modes)?;
                if val == 0 {
                    self.pc = usize::try_from(addr).or(Err(BadAddr))?;
                }
            }
            OpCode::LessThan => {
                let a = *self.read(modes)?;
                let b = *self.read(modes)?;
                let mut out = self.read(modes)?;
                let res = if a < b { 1 } else { 0 };
                out.write(res)?;
            }
            OpCode::Equals => {
                let a = *self.read(modes)?;
                let b = *self.read(modes)?;
                let mut out = self.read(modes)?;
                let res = if a == b { 1 } else { 0 };
                out.write(res)?;
            }
            OpCode::AdjustRelativeBase => {
                let offset = *self.read(modes)?;
                self.relative_base += offset;
            }
            OpCode::Halt => return Ok(StepResult::Halt),
        }
        Ok(StepResult::Continue)
    }

    pub fn run(&mut self) -> R<&[i64]> {
        let mut result = Ok(StepResult::Continue);
        loop {
            match result {
                Ok(StepResult::Continue) => result = self.step(),
                Ok(StepResult::Halt) => return Ok(&self.output),
                Err(e) => return Err(e),
            };
        }
    }
    pub fn run_0(&mut self) -> R<i64> {
        match self.run() {
            Ok(_) => self.get(0),
            Err(e) => Err(e),
        }
    }

    pub fn run_interactive(&mut self) -> R<&[i64]> {
        self.interactive = true;
        self.run()
    }

    pub fn run_with_input(&mut self, input: &[i64]) -> R<PartialOutput> {
        self.add_input(input);
        match self.run() {
            Ok(_) => Ok(PartialOutput::Finished(self.drain_ouput())),
            Err(MissingInput) => Ok(PartialOutput::Paused(self.drain_ouput())),
            Err(e) => Err(e),
        }
    }

    pub fn set(&mut self, addr: impl N, val: i64) -> R<()> {
        *self
            .data
            .get_mut(addr.try_into().or(Err(BadAddr))?)
            .ok_or(BadAddr)? = val;
        Ok(())
    }
    pub fn get(&self, addr: impl N) -> R<i64> {
        self.data
            .get(addr.try_into().or(Err(BadAddr))?)
            .copied()
            .ok_or(BadAddr)
    }
    pub fn get_mut(&mut self, addr: impl N) -> R<&mut i64> {
        let uaddr = addr.try_into().or(Err(BadAddr))?;

        let refr = self
            .data
            .get_mut(uaddr)
            .unwrap_or(self.other_data.entry(uaddr).or_insert(0));
        Ok(refr)
    }
}

pub enum PartialOutput {
    Finished(Vec<i64>),
    Paused(Vec<i64>),
}
impl PartialOutput {
    pub fn output(&self) -> &[i64] {
        match self {
            PartialOutput::Finished(output) => output,
            PartialOutput::Paused(output) => output,
        }
    }
    pub fn is_finished(&self) -> bool {
        matches!(self, PartialOutput::Finished(_))
    }
}

pub trait N: TryInto<usize, Error: Debug> {}
impl<T> N for T where T: TryInto<usize, Error: Debug> {}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum StepResult {
    Continue,
    Halt,
}
#[derive(Debug, Eq, PartialEq)]
pub enum ProgramError {
    BadAddr,
    WriteToImm,
    BadParamMode(i64),
    BadOpcode(i64),
    MissingInput,
}
type R<T> = Result<T, ProgramError>;
