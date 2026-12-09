use common::puzzle::PuzzlePart;

use crate::{Relation, find_shovel};

pub struct Puzzle07a {}

impl PuzzlePart for Puzzle07a {
    fn description() -> &'static str {
        "Find the SHOVEL given some vague instructions about where various points are."
    }

    fn solve(input: &str) -> String {
        let relations = input.lines().map(Relation::parse).collect::<Vec<_>>();

        let shovel = find_shovel(&relations);

        format!("{},{}", shovel.x(), shovel.y())
    }
}
