use std::collections::HashMap;

use common::puzzle::PuzzlePart;

use crate::program_distance;

pub struct Puzzle02b {}

impl PuzzlePart for Puzzle02b {
    fn description() -> &'static str {
        "Find the furthest distance that the robot could travel by rearranging the program."
    }

    fn solve(input: &str) -> String {
        let mut freqs: HashMap<char, usize> = HashMap::new();

        for c in input.trim().chars() {
            freqs.entry(c).and_modify(|n| *n += 1).or_insert(1);
        }

        // arrange the characters in reverse order ("rvbgyo"); since we start on 'r'
        // we should move based on those first
        let mut program = String::new();

        // TODO: compute without using the same code?
        for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
            let n = freqs.get(&c).copied().unwrap_or_default();
            program.push_str(&c.to_string().repeat(n));
        }

        program_distance(&program).to_string()
    }
}
