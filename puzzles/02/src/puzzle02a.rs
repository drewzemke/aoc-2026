use common::puzzle::PuzzlePart;

use crate::program_distance;

pub struct Puzzle02a {}

impl PuzzlePart for Puzzle02a {
    fn description() -> &'static str {
        "Find the distance along a series of waypoints that a program causes a robot to travel."
    }

    fn solve(input: &str) -> String {
        program_distance(input).to_string()
    }
}
