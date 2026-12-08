use common::puzzle::PuzzlePart;

use crate::Barcode;

pub struct Puzzle04a {}

impl PuzzlePart for Puzzle04a {
    fn description() -> &'static str {
        "Find the number of instructions required to describe some codes with holes."
    }

    fn solve(input: &str) -> String {
        input
            .lines()
            .map(Barcode::parse)
            .map(|code| code.shortest_matching_pattern().len())
            .sum::<usize>()
            .to_string()
    }
}
