use std::collections::{HashMap, HashSet};

use common::point::Point;

pub mod puzzle07a;
pub mod puzzle07b;
pub mod relation;

pub use relation::Relation;

const SHOVEL: &str = "SHOVEL";

/// resolves relations until the shovel is found
pub fn find_shovel(relations: &[Relation]) -> Point {
    let mut used_rel_set: HashSet<&Relation> = HashSet::new();
    let mut locations: HashMap<&String, Point> = HashMap::new();

    // let mut dbg_iter = 0;

    // this loop eventually terminates, trust
    loop {
        // println!("iter: {dbg_iter}");
        // println!("used_rel_set size: {}", used_rel_set.len());
        // dbg_iter += 1;

        if used_rel_set.len() == relations.len() {
            break;
        }

        for rel in relations {
            // skip relations that we've already seen
            if used_rel_set.contains(rel) {
                continue;
            }

            // see if we can apply this rel
            match rel {
                Relation::Absolute { name, location } => {
                    locations.insert(name, *location);
                    used_rel_set.insert(rel);
                }
                Relation::Relative { name, offset, from } => {
                    if let Some(from_pt) = locations.get(from) {
                        locations.insert(name, from_pt + offset);
                        used_rel_set.insert(rel);
                    }
                }
                Relation::Between {
                    name,
                    endpts: (left, right),
                } => {
                    if let Some(left_pt) = locations.get(left)
                        && let Some(right_pt) = locations.get(right)
                    {
                        let mid_pt = (
                            (left_pt.x() + right_pt.x()) / 2,
                            (left_pt.y() + right_pt.y()) / 2,
                        );
                        locations.insert(name, mid_pt.into());
                        used_rel_set.insert(rel);
                    }
                }
            }
        }

        if let Some(shovel) = locations.get(&SHOVEL.to_string()) {
            return *shovel;
        }
    }

    panic!("no shovel!")
}
