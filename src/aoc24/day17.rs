use crate::PuzzleResult;
use itertools::Itertools;
use std::fmt::{Display, Formatter};

pub fn part1(string: &str) -> PuzzleResult {
    let mut program = Program::from(string);
    let mut output = Vec::new();
    while program.index < program.program.len() {
        if let Some(val) = program.run() {
            output.push(val);
        }
    }
    PuzzleResult::String(output.iter().join(","))
}

pub fn part2(string: &str) -> PuzzleResult {
    let mut program = Program::from(string);
    /*
    My input program essentially boils down to the following:
        A ... -> B
        OUT B % 8
        A / 3 -> A
        LOOP if A > 0
        END
     */
    let result = program.self_replication(0, 0).unwrap();
    PuzzleResult::USize(result)
}

#[derive(Debug)]
struct Program {
    index: usize,
    reg_a: usize,
    reg_b: usize,
    reg_c: usize,
    program: Vec<usize>,
}

impl Program {
    fn run(&mut self) -> Option<usize> {
        let mut result = None;
        while self.index < self.program.len() {
            let opcode_value = self.program[self.index];
            let operand = self.program[self.index + 1];
            let combo = match operand {
                0..4 => operand,
                4 => self.reg_a,
                5 => self.reg_b,
                6 => self.reg_c,
                7.. => 0,
            };
            match Opcode::from(opcode_value) {
                Opcode::Adv => self.reg_a /= 2usize.pow(combo as u32),
                Opcode::Bxl => self.reg_b ^= operand,
                Opcode::Bst => self.reg_b = combo % 8,
                Opcode::Bxc => self.reg_b ^= self.reg_c,
                Opcode::Bdv => self.reg_b = self.reg_a / 2usize.pow(combo as u32),
                Opcode::Cdv => self.reg_c = self.reg_a / 2usize.pow(combo as u32),
                Opcode::Jnz => {
                    if self.reg_a != 0 {
                        self.index = operand as usize;
                        break;
                    }
                }
                Opcode::Out => result = Some(combo % 8),
            }
            self.index += 2;
        }
        result
    }

    fn self_replication(&mut self, index: usize, next: usize) -> Option<usize> {
        let prev_a = next * 8;
        for i in 0..8 {
            let possible_a = prev_a + i;
            self.index = 0;
            self.reg_a = possible_a;
            self.reg_b = 0;
            self.reg_c = 0;
            if let Some(output) = self.run() {
                let prog_index = self.program.len() - 1 - index as usize;
                if output == self.program[prog_index] {
                    if prog_index == 0 {
                        return Some(possible_a);
                    }
                    let result = self.self_replication(index + 1, possible_a);
                    if result.is_some() {
                        return result;
                    }
                }
            }
        }
        None
    }
}


impl From<&str> for Program {
    fn from(string: &str) -> Self {
        let lines = string.lines().collect_vec();
        Program {
            index: 0,
            reg_a: lines[0][12..].parse::<usize>().unwrap(),
            reg_b: lines[1][12..].parse::<usize>().unwrap(),
            reg_c: lines[2][12..].parse::<usize>().unwrap(),
            program: lines[4][9..]
                .split(",")
                .map(|s| s.parse::<usize>().unwrap())
                .collect_vec(),
        }
    }
}

impl Display for Program {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Program [")
            .and_then(|_| writeln!(f, "  index: {}", self.index))
            .and_then(|_| writeln!(f, "  reg_a: {}", self.reg_a))
            .and_then(|_| writeln!(f, "  reg_b: {}", self.reg_b))
            .and_then(|_| writeln!(f, "  reg_c: {}", self.reg_c))
            .and_then(|_| writeln!(f, "  program: {:?}", self.program))
            .and_then(|_| writeln!(f, "]"))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Opcode {
    Adv,
    Bxl,
    Bst,
    Jnz,
    Bxc,
    Out,
    Bdv,
    Cdv,
}

impl From<usize> for Opcode {
    fn from(value: usize) -> Self {
        match value {
            0 => Opcode::Adv,
            1 => Opcode::Bxl,
            2 => Opcode::Bst,
            3 => Opcode::Jnz,
            4 => Opcode::Bxc,
            5 => Opcode::Out,
            6 => Opcode::Bdv,
            7 => Opcode::Cdv,
            _ => unreachable!(),
        }
    }
}

const EXAMPLE: &str = "\
Register A: 729
Register B: 0
Register C: 0

Program: 0,1,5,4,3,0
";

crate::aoc! {
    part1 { EXAMPLE => "4,6,3,5,6,3,5,2,1,0" }
}
