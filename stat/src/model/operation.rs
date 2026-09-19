use std::ops::{Mul, Neg};

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Operation {
    Remove(usize),
    Add(usize),
}

impl Operation {
    pub fn stacks(&self) -> usize {
        match self {
            Operation::Add(s) | Operation::Remove(s) => *s,
        }
    }

    pub fn is_add(&self) -> bool {
        matches!(self, Operation::Add(_))
    }
}

impl From<Operation> for f64 {
    fn from(op: Operation) -> Self {
        match op {
            Operation::Add(s) => s as f64,
            Operation::Remove(s) => -(s as f64),
        }
    }
}

impl Mul<Operation> for f64 {
    type Output = f64;

    fn mul(self, rhs: Operation) -> f64 {
        self * f64::from(rhs)
    }
}

impl Mul<f64> for Operation {
    type Output = f64;

    fn mul(self, rhs: f64) -> f64 {
        rhs * self
    }
}

impl Neg for Operation {
    type Output = Self;

    fn neg(self) -> Self {
        match self {
            Operation::Add(s) => Operation::Remove(s),
            Operation::Remove(s) => Operation::Add(s),
        }
    }
}
