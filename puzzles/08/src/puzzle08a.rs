use common::puzzle::PuzzlePart;

use crate::{Parameters, build_password};

pub struct Puzzle08a {}

impl PuzzlePart for Puzzle08a {
    fn description() -> &'static str {
        "Find a password by using an 'algorithm' to construct a long string."
    }

    fn solve(input: &str) -> String {
        let params = Parameters::parse(input);

        build_password(&params)
    }
}
