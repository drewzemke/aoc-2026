use common::puzzle::PuzzlePart;

use crate::WireGrid;

pub struct Puzzle09a {}

impl PuzzlePart for Puzzle09a {
    fn description() -> &'static str {
        "Compute the number of microseconds required to print a partially-repaired circuit board."
    }

    fn solve(input: &str) -> String {
        let grid = WireGrid::parse(input);

        let partial_repair = grid.partial_repair();

        // println!("\n{}\n", *partial_repair);

        partial_repair.print_time().to_string()
    }
}
