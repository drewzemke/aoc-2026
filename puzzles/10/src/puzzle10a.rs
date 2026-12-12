use common::puzzle::PuzzlePart;

use crate::RobotMaze;

pub struct Puzzle10a {}

impl PuzzlePart for Puzzle10a {
    fn description() -> &'static str {
        "Find the products of numbers of steps needed to get some robots to navigate some mazes."
    }

    fn solve(input: &str) -> String {
        input
            .split("\n\n")
            .map(RobotMaze::parse)
            .map(|maze| maze.min_steps())
            .product::<usize>()
            .to_string()
    }
}
