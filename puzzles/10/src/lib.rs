use common::{grid_def, point::Point};

pub mod puzzle10a;
pub mod puzzle10b;

#[derive(Debug, Clone)]
pub enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => unreachable!(),
        }
    }
}

grid_def!(RobotMaze, Tile);

impl RobotMaze {
    pub fn min_steps(&self) -> usize {
        let robots = self.rows().enumerate().flat_map(|(row_idx, row)| {
            row.enumerate().filter_map(move |(col_idx, t)| {
                matches!(t, Tile::Robot).then_some(Point::from((row_idx, col_idx)))
            })
        });

        let shelters = self.rows().enumerate().flat_map(|(row_idx, row)| {
            row.enumerate().filter_map(move |(col_idx, t)| {
                matches!(t, Tile::Shelter).then_some(Point::from((row_idx, col_idx)))
            })
        });

        // this pairing works out, trust
        let mut steps = 0;
        for (robot, shelter) in robots.zip(shelters) {
            let path = self
                .shortest_path(robot, shelter, |t| !matches!(t, Tile::Crystal))
                .expect("trust");

            steps += path.len() - 1;
        }

        steps
    }
}
