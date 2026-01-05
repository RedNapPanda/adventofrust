use crate::aoc19::intcode::opcode::Opcode;
use itertools::Itertools;

#[derive(Debug, Clone)]
pub struct Intcode {
    pub pos: usize,
    pub code: Vec<usize>,
}

impl Intcode {    
    pub fn execute(&mut self) -> bool {
        if self.pos >= self.code.len() - 4 {
            return false;
        }
        let opcode = Opcode::from(self.code[self.pos]);
        if opcode == Opcode::Halt {
            return false;
        }
        if self.pos + opcode.params() >= self.code.len() {
            return false;
        }
        let op_result = match opcode {
            Opcode::Add => Some(self.code[self.pos + 1] + self.code[self.pos + 2]),
            Opcode::Mul => Some(self.code[self.pos + 1] * self.code[self.pos + 2]),
            Opcode::In => {
                let a = self.code[self.pos + 1];
                self.code[a] = self.code[self.pos + 2];
                None
            },
            Opcode::Out => {
                print!("{}", self.code[self.code[self.pos + 1]]);
                None
            },
            _ => None,
        };
        if let Some(r) = op_result {
            let i = self.code[self.pos + 3];
            self.code[i] = r;
            self.pos += opcode.params() + 2;
            true
        } else {
            false
        }
    }
}

impl From<&str> for Intcode {
    fn from(input: &str) -> Self {
        Intcode {
            pos: 0,
            code: input.trim().split(",").map(|x| x.parse::<usize>().unwrap()).collect_vec(),
        }
    }
}