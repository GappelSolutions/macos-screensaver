use figlet_rs::{FIGfont, FIGure};

pub fn get_logo(text: &str) -> (String, u32) {
    let font = get_figlet_font();
    let figure = get_figlet_figure(&font, text);
    let logo_string = figure.to_string().replace("\n", "\r\n");
    (logo_string, figure.height)
}

fn get_figlet_font() -> FIGfont {
    FIGfont::standard().unwrap()
}

fn get_figlet_figure<'a>(font: &'a FIGfont, text: &'a str) -> FIGure<'a> {
    font.convert(text).unwrap()
}
