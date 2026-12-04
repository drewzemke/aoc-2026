use common::puzzle::PuzzlePart;

use crate::TreeGrid;

pub struct Puzzle03b {}

impl PuzzlePart for Puzzle03b {
    fn description() -> &'static str {
        "Count the number of squares in a grid that appear with any rotation."
    }

    fn solve(input: &str) -> String {
        TreeGrid::parse(input)
            .count_squares_with_rotation()
            .to_string()
    }
}
