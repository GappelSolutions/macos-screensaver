use crossterm::style::Color;
use rand::{rng, Rng};

pub trait RandomColor {
    fn random() -> Self;
}

/// get random color except black and white
impl RandomColor for Color {
    fn random() -> Self {
        let mut rng = rng();
        match rng.random_range(0..14) {
            0 => Color::Red,
            1 => Color::Green,
            2 => Color::Yellow,
            3 => Color::Blue,
            4 => Color::Magenta,
            5 => Color::Cyan,
            6 => Color::DarkGrey,
            7 => Color::Grey,
            8 => Color::DarkRed,
            9 => Color::DarkGreen,
            10 => Color::DarkYellow,
            11 => Color::DarkBlue,
            12 => Color::DarkMagenta,
            _ => Color::DarkCyan,
        }
    }
}
