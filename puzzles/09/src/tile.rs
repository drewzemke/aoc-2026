#[derive(Debug, Clone, Copy)]
pub enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    NorthWest,
    NorthEast,
    SouthWest,
    SouthEast,
}

impl Tile {
    pub fn base_print_time(&self) -> u64 {
        match self {
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::NorthWest => 5,
            Tile::NorthEast => 7,
            Tile::SouthWest => 11,
            Tile::SouthEast => 13,
        }
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::NorthWest,
            '7' => Self::NorthEast,
            'L' => Self::SouthWest,
            'J' => Self::SouthEast,
            _ => unreachable!(),
        }
    }
}

impl From<Tile> for char {
    fn from(tile: Tile) -> Self {
        match tile {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::NorthWest => 'F',
            Tile::NorthEast => '7',
            Tile::SouthWest => 'L',
            Tile::SouthEast => 'J',
        }
    }
}
