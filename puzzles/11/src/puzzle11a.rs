use common::puzzle::PuzzlePart;

use crate::Instruction;

pub struct Puzzle11a {}

impl PuzzlePart for Puzzle11a {
    fn description() -> &'static str {
        "Find the output of some instructions when given an initial value of 2026."
    }

    fn solve(input: &str) -> String {
        input
            .lines()
            .map(Instruction::parse)
            .fold(2026, |acc, inst| inst.apply(acc))
            .to_string()
    }
}
