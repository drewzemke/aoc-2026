use common::{dir::Dir4 as Dir, grid_def, point::Point};

pub use tile::Tile;

pub mod puzzle09a;
pub mod puzzle09b;

pub mod tile;

grid_def!(WireGrid, Tile);

impl WireGrid {
    pub fn print_time(&self) -> u64 {
        self.rows()
            .enumerate()
            .flat_map(|(row_idx, row)| {
                row.enumerate().map(move |(col_idx, t)| {
                    (1 + row_idx as u64 + 1000 * col_idx as u64) * t.base_print_time()
                })
            })
            .sum()
    }

    /// fills in as many tiles as possible that be deduced from the initial grid
    pub fn partial_repair(&self) -> Self {
        let mut grid = self.clone();

        let mut last_filled = 0;

        // iterate until things stop changing
        while grid.filled_tiles() != last_filled {
            // println!("\n{}\n", *grid);

            // println!("last filled: {last_filled}");
            last_filled = grid.filled_tiles();
            // println!("current filled: {last_filled}");

            for row_idx in 0..grid.height() {
                for col_idx in 0..grid.width() {
                    let pos = (row_idx, col_idx).into();
                    if !matches!(grid.at(pos), Some(Tile::Damaged)) {
                        continue;
                    }

                    if let Some(t) = grid.deduce_tile(pos) {
                        grid.put(t, pos);
                    }
                }
            }
        }

        grid
    }

    fn filled_tiles(&self) -> usize {
        self.rows()
            .flat_map(|row| row.filter(|t| !matches!(t, Tile::Obstruction | Tile::Damaged)))
            .count()
    }

    fn deduce_tile(&self, pos: Point) -> Option<Tile> {
        let mut fixed = Vec::new();
        let mut open = Vec::new();

        // check the tiles in all four directions from this one, and see if they could
        // possibly have an outlet into this one from that direction

        if let Some(t) = self.at(pos + Point::from((-1, 0))) {
            if matches!(t, Tile::Vertical | Tile::NorthWest | Tile::NorthEast) {
                fixed.push(Dir::North);
            } else if matches!(t, Tile::Damaged) {
                open.push(Dir::North);
            }
        }

        if let Some(t) = self.at(pos + Point::from((1, 0))) {
            if matches!(t, Tile::Vertical | Tile::SouthWest | Tile::SouthEast) {
                fixed.push(Dir::South);
            } else if matches!(t, Tile::Damaged) {
                open.push(Dir::South);
            }
        }

        if let Some(t) = self.at(pos + Point::from((0, -1))) {
            if matches!(t, Tile::Horizontal | Tile::SouthWest | Tile::NorthWest) {
                fixed.push(Dir::West);
            } else if matches!(t, Tile::Damaged) {
                open.push(Dir::West);
            }
        }

        if let Some(t) = self.at(pos + Point::from((0, 1))) {
            if matches!(t, Tile::Horizontal | Tile::SouthEast | Tile::NorthEast) {
                fixed.push(Dir::East);
            } else if matches!(t, Tile::Damaged) {
                open.push(Dir::East);
            }
        }

        // dbg!((pos, &fixed, &open));

        if fixed.len() == 2 {
            tile_from_two_dirs(fixed[0], fixed[1])
        } else if fixed.len() == 1 && open.len() == 1 {
            tile_from_two_dirs(fixed[0], open[0])
        } else if fixed.is_empty() && open.len() == 2 {
            tile_from_two_dirs(open[0], open[1])
        } else {
            None
        }
    }
}

fn tile_from_two_dirs(dir1: Dir, dir2: Dir) -> Option<Tile> {
    match [dir1, dir2] {
        [Dir::North, Dir::South] | [Dir::South, Dir::North] => Some(Tile::Vertical),
        [Dir::East, Dir::West] | [Dir::West, Dir::East] => Some(Tile::Horizontal),
        [Dir::South, Dir::East] | [Dir::East, Dir::South] => Some(Tile::NorthWest),
        [Dir::South, Dir::West] | [Dir::West, Dir::South] => Some(Tile::NorthEast),
        [Dir::North, Dir::East] | [Dir::East, Dir::North] => Some(Tile::SouthWest),
        [Dir::North, Dir::West] | [Dir::West, Dir::North] => Some(Tile::SouthEast),
        _ => None,
    }
}
