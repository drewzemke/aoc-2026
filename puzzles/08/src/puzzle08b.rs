use common::puzzle::PuzzlePart;

use crate::{Parameters, build_password};

pub struct Puzzle08b {}

impl PuzzlePart for Puzzle08b {
    fn description() -> &'static str {
        "Find a password by using an 'algorithm' to construct a VERY long string."
    }

    fn solve(input: &str) -> String {
        let mut params = Parameters::parse(input);

        params.start += 100000000000000;

        build_password(&params)
    }
}
