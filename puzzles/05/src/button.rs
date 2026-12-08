#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    pub fn parse(input: &str) -> Self {
        let rest = input.strip_prefix('[').expect("button starts with '['");
        let (first, rest) = rest.split_at(1);
        match first.chars().next().expect("button not empty") {
            // append or replace
            c @ '0'..='9' => {
                let d = c.to_digit(10).expect("parse digit");
                match rest.strip_prefix("->") {
                    Some(rest) => {
                        let d2 = rest
                            .chars()
                            .next()
                            .and_then(|c| c.to_digit(10))
                            .expect("parse replace button");
                        Self::Replace(d, d2)
                    }
                    None => Self::Append(d),
                }
            }

            // mult
            '*' => {
                let d = rest
                    .chars()
                    .next()
                    .and_then(|c| c.to_digit(10))
                    .expect("parse mult button");
                Self::Mult(d)
            }

            // div
            '/' => {
                let d = rest
                    .chars()
                    .next()
                    .and_then(|c| c.to_digit(10))
                    .expect("parse mult button");
                Self::Div(d)
            }

            // oct
            'o' => Self::Oct,

            // bksp
            'b' => Self::Bksp,

            // something's not right
            c => panic!("illegal character: {c}"),
        }
    }
}
