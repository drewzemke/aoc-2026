pub mod puzzle08a;
pub mod puzzle08b;

#[derive(Debug)]
pub struct Parameters {
    seed: String,
    start: usize,
    len: usize,
}

impl Parameters {
    pub fn parse(input: &str) -> Self {
        let mut lines = input.lines();

        let line1 = lines.next().expect("input has enough lines");
        let seed = line1.strip_prefix("Seed: ").expect("correct prefix").into();

        let line2 = lines.next().expect("input has enough lines");
        let start = line2
            .strip_prefix("Password start: ")
            .expect("correct prefix")
            .parse()
            .expect("parse start");

        let line3 = lines.next().expect("input has enough lines");
        let len = line3
            .strip_prefix("Password length: ")
            .expect("correct prefix")
            .parse()
            .expect("parse start");

        Self { seed, start, len }
    }
}

pub fn build_password(params: &Parameters) -> String {
    // generate cutoff values
    // I could probably just compute these arithmetically but I'm feeling lazy
    let mut cutoffs = Vec::new();
    let mut n = params.seed.len();
    for step in 1.. {
        cutoffs.push((step, n));
        if n >= params.start + params.len {
            break;
        }

        n += step;
    }

    (params.start - 1..params.start - 1 + params.len)
        .map(|idx| get_password_char(params, idx, &cutoffs))
        .collect()
}

fn get_password_char(params: &Parameters, idx: usize, cutoffs: &[(usize, usize)]) -> char {
    if idx < params.seed.len() {
        return params.seed.chars().nth(idx).expect("get seed char");
    }

    // find the first cutoff that's bigger than idx
    let (step, cutoff) = cutoffs
        .iter()
        .find(|&(_, c)| *c > idx)
        .expect("find least cutoff");

    // count backwards from the cutoff by the index
    let sub_idx = cutoff - idx - 1;

    // compute the smaller index that the character at `idx` was based on
    let new_idx = step - 2 + sub_idx;

    get_password_char(params, new_idx, cutoffs)
}
