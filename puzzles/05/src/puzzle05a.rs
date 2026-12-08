use common::puzzle::PuzzlePart;

use crate::{Button, Screen, ScreenGraph};

pub struct Puzzle05a {}

impl PuzzlePart for Puzzle05a {
    fn description() -> &'static str {
        "Compute the sum of all numbers obtainable from three button presses on a fancy microwave."
    }

    fn solve(input: &str) -> String {
        let buttons = input.split(' ').map(Button::parse).collect::<Vec<_>>();

        let graph = ScreenGraph::build_limited(&buttons, 3);

        graph.screens().map(Screen::value).sum::<u32>().to_string()
    }
}
