use crate::button::Button;

#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct Screen(u32);

impl Screen {
    pub fn new(value: u32) -> Self {
        Self(value)
    }

    pub fn press(&self, button: &Button) -> Self {
        let value = match button {
            Button::Append(v) => self.0 * 10 + v,
            Button::Mult(v) => self.0 * v,
            Button::Div(v) => self.0 / v,
            Button::Replace(v1, v2) => self
                .0
                .to_string()
                .replace(&v1.to_string(), &v2.to_string())
                .parse()
                .expect("parse replaced value"),
            Button::Oct => format!("{:o}", self.0)
                .parse()
                .expect("parse octal transformation"),
            Button::Bksp => self.0 / 10,
        };

        if value > 9999 {
            return self.clone();
        }

        Self(value)
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_press_append() {
        let d1 = Screen::default();

        let d2 = d1.press(&Button::Append(3));
        assert_eq!(d2.value(), 3);

        let d3 = d2.press(&Button::Append(4));
        assert_eq!(d3.value(), 34);
    }

    #[test]
    fn test_press_mult() {
        let d1 = Screen::default();

        let d2 = d1.press(&Button::Mult(11));
        assert_eq!(d2.value(), 0);

        let d3 = Screen::new(123);

        let d4 = d3.press(&Button::Mult(11));
        assert_eq!(d4.value(), 1353);
    }

    #[test]
    fn test_press_div() {
        let d1 = Screen::new(118);

        let d2 = d1.press(&Button::Div(7));
        assert_eq!(d2.value(), 16);

        let d3 = d2.press(&Button::Div(7));
        assert_eq!(d3.value(), 2);
    }

    #[test]
    fn test_press_replace() {
        let d1 = Screen::new(101);

        let d2 = d1.press(&Button::Replace(1, 8));
        assert_eq!(d2.value(), 808);

        let d3 = Screen::default();

        let d4 = d3.press(&Button::Replace(0, 8));
        assert_eq!(d4.value(), 8);
    }

    #[test]
    fn test_press_oct() {
        let d1 = Screen::new(123);

        let d2 = d1.press(&Button::Oct);
        assert_eq!(d2.value(), 173);

        let d3 = d2.press(&Button::Oct);
        assert_eq!(d3.value(), 255);
    }

    #[test]
    fn test_press_bksp() {
        let d1 = Screen::new(26);

        let d2 = d1.press(&Button::Bksp);
        assert_eq!(d2.value(), 2);

        let d3 = d2.press(&Button::Bksp);
        assert_eq!(d3.value(), 0);

        let d4 = d3.press(&Button::Bksp);
        assert_eq!(d4.value(), 0);
    }

    #[test]
    fn test_mult_does_not_exceed_four_digits() {
        let d1 = Screen::new(4096);

        let d2 = d1.press(&Button::Mult(2));
        assert_eq!(d2.value(), 8192);

        let d3 = d2.press(&Button::Mult(2));
        assert_eq!(d3.value(), 8192);
    }
}
