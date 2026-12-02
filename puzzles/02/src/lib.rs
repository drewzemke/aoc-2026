pub mod puzzle02a;
pub mod puzzle02b;

pub fn program_distance(program: &str) -> u32 {
    // the waypoints look like:
    //   roygbvroygbvroygbvroygbvroygbvroygbv...

    // map each program input to a number: r -> 0, o -> 1, y -> 2,
    let program = program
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

    pos
}
