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
    fn has_square(&self, top_left: Point, size: usize) -> bool {
        let bottom_left = self
            .at(top_left + Point::from((0, size)))
            .is_some_and(|t| matches!(t, Tile::Tree));
        let top_right = self
            .at(top_left + Point::from((size, 0)))
            .is_some_and(|t| matches!(t, Tile::Tree));
        let bottom_right = self
            .at(top_left + Point::from((size, size)))
            .is_some_and(|t| matches!(t, Tile::Tree));
        let top_left = self.at(top_left).is_some_and(|t| matches!(t, Tile::Tree));

        bottom_left && bottom_right && top_right && top_left
    }

    pub fn count_squares(&self) -> u32 {
        let height = self.height();
        let width = self.width();

        let mut count = 0;

        for row_idx in 0..height {
            for col_idx in 0..width {
                for size in 1..(usize::min(height - row_idx, width - col_idx)) {
                    let top_left = (row_idx, col_idx).into();
                    if self.has_square(top_left, size) {
                        // dbg!((top_left, size));
                        count += 1;
                    }
                }
            }
        }

        count
    }
}
