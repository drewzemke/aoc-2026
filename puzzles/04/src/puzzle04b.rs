use common::puzzle::PuzzlePart;

use crate::Barcode;

pub struct Puzzle04b {}

impl PuzzlePart for Puzzle04b {
    fn description() -> &'static str {
        "Find the number of instructions required to describe some one really long barcode."
    }

    fn solve(input: &str) -> String {
        let code = Barcode::parse(&input.lines().collect::<String>());

        code.shortest_matching_pattern().len().to_string()
    }
}
