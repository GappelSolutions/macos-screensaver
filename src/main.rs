use std::{
    env,
    io::{stdout, Write},
    thread,
    time::Duration,
};

use crossterm::{
    cursor::{self, MoveTo},
    event::{self, Event, KeyCode, KeyModifiers},
    queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::renderer::{colors::RandomColor, figlet::get_logo};

mod renderer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rainbow_delay = 100;
    let move_speed = 0.2;
    let mut stdout = stdout();
    terminal::enable_raw_mode()?;
    queue!(stdout, cursor::Hide, Clear(ClearType::All))?;

    let mut text = String::from("DvD");
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        text = String::from(&args[1]);
    }

    let logo = get_logo(&text);

    let mut color = Color::White;
    let mut new_color = Color::random();

    loop {
        while new_color == color {
            new_color = Color::random()
        }

        color = new_color;

        queue!(
            stdout,
            Clear(ClearType::All),
            MoveTo(0, 0),
            SetForegroundColor(color),
            Print(String::from(&logo.0)),
            ResetColor
        )?;

        thread::sleep(Duration::from_millis(rainbow_delay));

        if event::poll(Duration::from_millis(0))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.code == KeyCode::Char('x')
                    && key_event.modifiers == KeyModifiers::CONTROL
                {
                    break;
                }
            }
        }
    }

    queue!(stdout, Clear(ClearType::All), cursor::Show)?;
    terminal::disable_raw_mode()?;
    stdout.flush()?;

    println!("\nAnimation finished. Thanks for watching!");
    Ok(())
}
