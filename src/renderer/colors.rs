use crossterm::style::Color;
use rand::random_range;

pub trait RandomColor {
    fn random(exclude: Option<Color>) -> Self;
}

impl RandomColor for Color {
    fn random(exclude: Option<Color>) -> Self {
        loop {
            let new_color = match random_range(0..14) {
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
            };

            if exclude.is_none() || exclude.unwrap() != new_color {
                return new_color;
            }
        }
    }
}
