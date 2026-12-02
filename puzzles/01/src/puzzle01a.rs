use std::{cmp::Reverse, collections::HashMap};

use common::puzzle::PuzzlePart;

pub struct Puzzle01a {}

impl PuzzlePart for Puzzle01a {
    fn description() -> &'static str {
        "Find the product of the three most common ids in a list."
    }

    fn solve(input: &str) -> String {
        let mut freq_map: HashMap<u32, usize> = HashMap::new();

        for line in input.lines() {
            let id: u32 = line.parse().expect("parse num");

            freq_map.entry(id).and_modify(|n| *n += 1).or_insert(1);
        }

        let mut freq_list: Vec<(u32, usize)> = freq_map.into_iter().collect();

        freq_list.sort_by_key(|(_, n)| Reverse(*n));

        (freq_list[0].0 * freq_list[1].0 * freq_list[2].0).to_string()
    }
}
