pub mod puzzle11a;
pub mod puzzle11b;

#[derive(Debug)]
pub enum Operation {
    AddToAcc(i64),
    SubAccFrom(i64),
}

impl Operation {
    fn parse(input: &str) -> Option<(Self, &str)> {
        let rest = input.strip_prefix("acc = ")?;
        if let Some(rest) = rest.strip_prefix("acc + ") {
            if let Some((num_str, rest)) = rest.split_once(' ') {
                let num = num_str.parse().ok()?;
                Some((Self::AddToAcc(num), rest))
            } else {
                let num = rest.parse().ok()?;
                Some((Self::AddToAcc(num), ""))
            }
        } else {
            let (num_str, rest) = rest.split_once(' ')?;
            let num = num_str.parse().ok()?;
            let rest = if let Some(rest) = rest.strip_prefix("- acc ") {
                rest
            } else {
                rest.strip_prefix("- acc")?
            };
            Some((Self::SubAccFrom(num), rest))
        }
    }

    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::AddToAcc(v) => acc + *v,
            Operation::SubAccFrom(v) => *v - acc,
        }
    }
}

#[derive(Debug)]
pub enum Condition {
    AccGreaterThan(i64),
    AccLessThan(i64),
}

impl Condition {
    fn parse(input: &str) -> Option<Self> {
        let rest = input.strip_prefix("if acc ")?;
        if let Some(rest) = rest.strip_prefix("< ") {
            let num = rest.parse().ok()?;
            Some(Self::AccLessThan(num))
        } else {
            let rest = rest.strip_prefix("> ")?;
            let num = rest.parse().ok()?;
            Some(Self::AccGreaterThan(num))
        }
    }
    fn applies(&self, acc: i64) -> bool {
        match self {
            Condition::AccGreaterThan(v) => acc > *v,
            Condition::AccLessThan(v) => acc < *v,
        }
    }
}

#[derive(Debug)]
pub struct Instruction {
    op: Operation,
    cond: Option<Condition>,
}

impl Instruction {
    pub fn parse(input: &str) -> Self {
        let (op, rest) = Operation::parse(input).expect("parse op");
        let cond = Condition::parse(rest);
        Self { op, cond }
    }

    pub fn apply(&self, acc: i64) -> i64 {
        if self.cond.as_ref().is_none_or(|c| c.applies(acc)) {
            self.op.apply(acc)
        } else {
            acc
        }
    }
}
