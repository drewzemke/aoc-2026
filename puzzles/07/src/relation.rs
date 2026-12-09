use common::point::Point;

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Relation {
    Absolute {
        name: String,
        location: Point,
    },
    Relative {
        name: String,
        offset: Point,
        from: String,
    },
    Between {
        name: String,
        endpts: (String, String),
    },
}

impl Relation {
    // examples:
    //
    pub fn parse(input: &str) -> Relation {
        let (name, rest) = input.split_once(" ").expect("split at first space");
        let rest = rest.strip_prefix("is ").expect("remove 'is '");

        if let Some(rest) = rest.strip_prefix("at ") {
            // absolute
            let (x_str, y_str) = rest.split_once(',').expect("parse location");
            let x: i64 = x_str.parse().expect("parse x coord");
            let y: i64 = y_str.parse().expect("parse y coord");

            Self::Absolute {
                name: name.into(),
                location: (x, y).into(),
            }
        } else if let Some(rest) = rest.strip_prefix("between ") {
            // between
            let (left, right) = rest.split_once(" and ").expect("parse between points");
            Self::Between {
                name: name.into(),
                endpts: (left.into(), right.into()),
            }
        } else {
            // relative
            let (offset, from) = rest.split_once(" from ").expect("split offset and pt");

            let (x_str, y_str) = offset.split_once(',').expect("parse offset");
            let x: i64 = x_str.parse().expect("parse offset x coord");
            let y: i64 = y_str.parse().expect("parse offset y coord");

            Self::Relative {
                name: name.into(),
                offset: (x, y).into(),
                from: from.into(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_absolute_rel() {
        let input = "X is at 123,456";
        let rel = Relation::parse(input);
        assert_eq!(
            rel,
            Relation::Absolute {
                name: "X".into(),
                location: (123, 456).into()
            }
        );
    }

    #[test]
    fn test_parse_relative_rel() {
        let input = "Y is -2,+8 from X";
        let rel = Relation::parse(input);
        assert_eq!(
            rel,
            Relation::Relative {
                name: "Y".into(),
                offset: (-2, 8).into(),
                from: "X".into()
            }
        );
    }

    #[test]
    fn test_parse_between_rel() {
        let input = "Z is between X and Y";
        let rel = Relation::parse(input);
        assert_eq!(
            rel,
            Relation::Between {
                name: "Z".into(),
                endpts: ("X".into(), "Y".into())
            }
        );
    }
}
