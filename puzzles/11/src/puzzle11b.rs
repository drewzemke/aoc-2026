use std::collections::HashMap;

use common::puzzle::PuzzlePart;

use crate::Instruction;

pub struct Puzzle11b {}

impl PuzzlePart for Puzzle11b {
    fn description() -> &'static str {
        "Find the inputs that yield a value of 2026 when process by some instructions."
    }

    fn solve(input: &str) -> String {
        // let mut iter = 0;
        input
            .lines()
            .map(Instruction::parse)
            .fold(
                HashMap::from([(i64::MIN..0, 1), (0..i64::MAX, 1)]),
                |ranges, inst| {
                    // iter += 1;
                    let ranges = inst.apply_ranges(ranges);
                    // println!("iter {iter}: {}", ranges.keys().len());
                    ranges
                },
            )
            .into_iter()
            .filter_map(|(range, count)| range.contains(&2026).then_some(count))
            .sum::<usize>()
            .to_string()
    }
}
