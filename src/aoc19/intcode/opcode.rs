#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Opcode {
    Halt,
    Add,
    Mul,
    In,
    Out,
}

impl Opcode {
    pub fn params(&self) -> usize {
        match self {
            Opcode::Add => 2,
            Opcode::Mul => 2,
            Opcode::In => 1,
            Opcode::Out => 1,
            _ => 0
        }
    }
}

impl From<usize> for Opcode {
    fn from(opcode: usize) -> Self {
        match opcode % 10 {
            1 => Opcode::Add,
            2 => Opcode::Mul,
            3 => Opcode::In,
            4 => Opcode::Out,
            _ => Opcode::Halt,
        }
    }
}