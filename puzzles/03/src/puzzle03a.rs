use common::puzzle::PuzzlePart;

use crate::TreeGrid;

pub struct Puzzle03a {}

impl PuzzlePart for Puzzle03a {
    fn description() -> &'static str {
        "Count the number of squares in a grid."
    }

    fn solve(input: &str) -> String {
        TreeGrid::parse(input).count_squares().to_string()
    }
}
