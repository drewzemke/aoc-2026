use common::puzzle::PuzzlePart;

use crate::Graph;

pub struct Puzzle06a {}

impl PuzzlePart for Puzzle06a {
    fn description() -> &'static str {
        "Find the value in the center of a grid."
    }

    fn solve(input: &str) -> String {
        let graph = Graph::parse(input);

        // dbg!(&graph);

        graph.get_center_node().value().to_string()
    }
}
