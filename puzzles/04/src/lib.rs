pub mod puzzle04a;
pub mod puzzle04b;

#[derive(Debug, Clone)]
enum BarcodeSymbol {
    Color(char),
    Unknown,
}

#[derive(Debug, Clone)]
enum PatternMatchResult {
    Match,
    NoMatch,
    MatchAfterAssignment(char),
}

impl BarcodeSymbol {
    fn p_match(&self, p: &PatternSymbol) -> PatternMatchResult {
        match (self, p) {
            (BarcodeSymbol::Color(c1), PatternSymbol::Color(c2)) => {
                if c1 == c2 {
                    PatternMatchResult::Match
                } else {
                    PatternMatchResult::NoMatch
                }
            }
            (BarcodeSymbol::Unknown, PatternSymbol::Color(c)) => {
                PatternMatchResult::MatchAfterAssignment(*c)
            }
            (BarcodeSymbol::Color(c), PatternSymbol::Unspecified) => {
                PatternMatchResult::MatchAfterAssignment(*c)
            }
            (BarcodeSymbol::Unknown, PatternSymbol::Unspecified) => PatternMatchResult::Match,
        }
    }
}

pub struct Barcode(Vec<BarcodeSymbol>);

#[derive(Debug, Clone)]
pub enum PatternSymbol {
    Color(char),
    Unspecified,
}

pub struct Pattern(Vec<PatternSymbol>);

impl Pattern {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Barcode {
    pub fn parse(code: &str) -> Self {
        let symbols = code
            .chars()
            .map(|c| match c {
                'r' | 'o' | 'y' | 'g' | 'b' | 'v' => BarcodeSymbol::Color(c),
                '?' => BarcodeSymbol::Unknown,
                _ => panic!("unrecognized barcode character: '{c}'"),
            })
            .collect();
        Self(symbols)
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    pub fn shortest_matching_pattern(&self) -> Pattern {
        for p_len in 1..=self.len() {
            // dbg!(p_len);
            let mut pattern = vec![PatternSymbol::Unspecified; p_len];

            for idx in 0..self.len() {
                let barcode_symbol = &self.0[idx];
                let pattern_symbol = &mut pattern[idx % p_len];

                //     dbg!((&barcode_symbol, &pattern_symbol));

                let p_match = barcode_symbol.p_match(pattern_symbol);
                //     dbg!(&p_match);

                match p_match {
                    PatternMatchResult::Match => {}
                    PatternMatchResult::NoMatch => break,
                    PatternMatchResult::MatchAfterAssignment(c) => {
                        *pattern_symbol = PatternSymbol::Color(c)
                    }
                }

                if idx == self.len() - 1 {
                    return Pattern(pattern);
                }
            }
        }

        // last iteration should always match
        unreachable!("no pattern match for barcode {:?}", self.0);
    }
}
