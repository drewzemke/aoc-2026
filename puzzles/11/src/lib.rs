use std::{collections::HashMap, ops::Range};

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

    fn apply_range(&self, range: Range<i64>) -> Range<i64> {
        let Range { start, end } = range;
        match self {
            Operation::AddToAcc(v) => Range {
                start: add_inf(*v, start),
                end: add_inf(*v, end),
            },
            Operation::SubAccFrom(v) => Range {
                start: sub_inf(*v + 1, end),
                end: sub_inf(*v + 1, start),
            },
        }
    }
}

/// adds two i64s but treats the second as +/- infinity if it's i64::MAX / MIN
fn add_inf(a: i64, b: i64) -> i64 {
    if b == i64::MIN || b == i64::MAX {
        b
    } else {
        a + b
    }
}

/// subtracts two i64s but treats the second as +/- infinity if it's i64::MAX / MIN
fn sub_inf(a: i64, b: i64) -> i64 {
    if b == i64::MIN {
        i64::MAX
    } else if b == i64::MAX {
        i64::MIN
    } else {
        a - b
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

    /// the returned range is the range to which the condition applies,
    /// the second is the range to which the condition does not apply
    fn split_range(&self, range: Range<i64>) -> (Option<Range<i64>>, Option<Range<i64>>) {
        let Range { start, end } = range;

        match self {
            Condition::AccGreaterThan(v) => {
                if *v < start {
                    (Some(range), None)
                } else if *v < end {
                    (Some(*v + 1..end), Some(start..*v + 1))
                } else {
                    (None, Some(range))
                }
            }
            Condition::AccLessThan(v) => {
                if *v < start {
                    (None, Some(range))
                } else if *v < end {
                    (Some(start..*v), Some(*v..end))
                } else {
                    (Some(range), None)
                }
            }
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

    pub fn apply_ranges(&self, ranges: HashMap<Range<i64>, usize>) -> HashMap<Range<i64>, usize> {
        let mut new_ranges = HashMap::new();

        for (range, count) in ranges {
            if let Some(cond) = &self.cond {
                let (apply, no_apply) = cond.split_range(range);
                if let Some(apply) = apply
                    && !apply.is_empty()
                {
                    let range = self.op.apply_range(apply);
                    *new_ranges.entry(range).or_default() += count;
                }
                if let Some(no_apply) = no_apply
                    && !no_apply.is_empty()
                {
                    *new_ranges.entry(no_apply).or_default() += count;
                }
            } else {
                let range = self.op.apply_range(range);
                *new_ranges.entry(range).or_default() += count;
            }
        }
        new_ranges
    }
}
