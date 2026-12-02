use common::puzzle::PuzzlePart;

pub struct Puzzle02a {}

impl PuzzlePart for Puzzle02a {
    fn description() -> &'static str {
        "Find the distance along a series of waypoints that a program causes a robot to travel."
    }

    fn solve(input: &str) -> String {
        // the waypoints look like:
        //   roygbvroygbvroygbvroygbvroygbvroygbv...

        // map each program input to a number: r -> 0, o -> 1, y -> 2,
        let program = input
            .trim()
            .chars()
            .map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("Unrecognized character: {c}"),
            })
            .collect::<Vec<_>>();

        let mut pos = 0;

        for v in program {
            let rem = pos % 6;

            let jump = if rem >= v { 6 + v - rem } else { v - rem };

            pos += jump;

            // assert!(pos % 6 == v);
        }

        pos.to_string()
    }
}
