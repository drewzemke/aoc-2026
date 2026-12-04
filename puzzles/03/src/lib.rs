use common::{grid_def, point::Point};

pub mod puzzle03a;
pub mod puzzle03b;

#[derive(Clone, Debug)]
pub enum Tile {
    Tree,
    Nothing,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Self::Tree,
            '.' => Self::Nothing,
            _ => unreachable!(),
        }
    }
}

grid_def!(TreeGrid, Tile);

impl TreeGrid {
    /// `offset` is the displayment from the top-left-most corner to the next corner clockwise.
    ///   coordinates should be nonnegative
    fn has_square(&self, top_left: Point, offset: Point) -> bool {
        if !self.at(top_left).is_some_and(|t| matches!(t, Tile::Tree)) {
            return false;
        }

        if !self
            .at(top_left + offset)
            .is_some_and(|t| matches!(t, Tile::Tree))
        {
            return false;
        }

        // rotate 90 degrees clockwise
        let offset2 = Point::from((offset.col, -offset.row));
        if !self
            .at(top_left + offset + offset2)
            .is_some_and(|t| matches!(t, Tile::Tree))
        {
            return false;
        }

        // rotate 90 degrees clockwise again
        let offset3 = Point::from((offset2.col, -offset2.row));
        self.at(top_left + offset + offset2 + offset3)
            .is_some_and(|t| matches!(t, Tile::Tree))
    }

    pub fn count_squares(&self) -> u32 {
        let height = self.height();
        let width = self.width();

        let mut count = 0;

        for row_idx in 0..height {
            for col_idx in 0..width {
                for size in 1..(usize::min(height - row_idx, width - col_idx)) {
                    let top_left = (row_idx, col_idx).into();
                    if self.has_square(top_left, (0, size).into()) {
                        // dbg!((top_left, size));
                        count += 1;
                    }
                }
            }
        }

        count
    }

    pub fn count_squares_with_rotation(&self) -> u32 {
        let height = self.height();
        let width = self.width();

        let mut count = 0;

        for row_idx in 0..height {
            for col_idx in 0..width {
                for row_offset in 0..(height - row_idx) {
                    for col_offset in 1..(width - col_idx) {
                        let top_left = (row_idx, col_idx).into();
                        if self.has_square(top_left, (row_offset, col_offset).into()) {
                            count += 1;
                            // dbg!((top_left, (row_offset, col_offset)));
                        }
                    }
                }
            }
        }

        count
    }
}
