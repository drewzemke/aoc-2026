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
    let mut password = params.seed.clone();

    for iter in 1.. {
        if password.len() >= params.start + params.len {
            break;
        }

        // take the first `iter` chars of the current password
        // string and append them to the string in reverse order
        let sub = password[iter - 1..2 * iter - 1].to_string();
        for c in sub.chars().rev() {
            password.push(c);
        }

        // dbg!(&password);
    }

    password[params.start - 1..params.start - 1 + params.len].to_string()
}
