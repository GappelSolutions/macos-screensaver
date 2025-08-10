use figlet_rs::{FIGfont, FIGure};

pub fn get_logo(text: &str) -> Result<(String, u32), String> {
    let font = get_figlet_font()?;
    let figure = get_figlet_figure(&font, text)?;
    let logo_string = figure.to_string().replace("\n", "\r\n");
    Ok((logo_string, figure.height))
}

fn get_figlet_font() -> Result<FIGfont, String> {
    FIGfont::standard().map_err(|e| format!("Failed to load standard FIGfont: {}", e))
}

fn get_figlet_figure<'a>(font: &'a FIGfont, text: &'a str) -> Result<FIGure<'a>, String> {
    font.convert(text)
        .ok_or_else(|| format!("Failed to convert text: {}", text))
}
