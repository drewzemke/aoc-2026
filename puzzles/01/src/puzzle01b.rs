use std::collections::HashMap;

use common::puzzle::PuzzlePart;

pub struct Puzzle01b {}

impl PuzzlePart for Puzzle01b {
    fn description() -> &'static str {
        "Find the product of the three least common ids in a list."
    }

    fn solve(input: &str) -> String {
        let mut freq_map: HashMap<u32, usize> = HashMap::new();

        for line in input.lines() {
            let id: u32 = line.parse().expect("parse num");

            freq_map.entry(id).and_modify(|n| *n += 1).or_insert(1);
        }

        let mut freq_list: Vec<(u32, usize)> = freq_map.into_iter().collect();

        freq_list.sort_by_key(|(_, n)| *n);

        (freq_list[0].0 * freq_list[1].0 * freq_list[2].0).to_string()
    }
}
