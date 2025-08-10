use std::{
    env,
    io::{stdout, Write},
    time::Duration,
};

use crossterm::{
    cursor::{self, MoveTo},
    event::{self, Event, KeyCode, KeyModifiers},
    queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::renderer::{colors::RandomColor, figlet::get_logo, terminal_guard::TerminalGuard};

mod renderer;
use renderer::macos_mouse::create_mouse_blocker;
use renderer::movement::{Direction, Position};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _terminal_guard = TerminalGuard::new()?;
    let _mouse_blocker = create_mouse_blocker().ok();

    const BASE_TICK_MS: u64 = 20;
    const RAINBOW_BASE_TICK_MS: u64 = 40;

    let mut stdout = stdout();
    terminal::enable_raw_mode()?;
    queue!(stdout, cursor::Hide, Clear(ClearType::All))?;

    const DVD_ASCII: &str = r#"
  @@@@@@@@    @@@@@@@ 
     @@@@@   @@    @@@
 @@   @@ @@ @@ @@   @@
 @@   @@ @@@@  @@   @@
 @@@@@@  %@@@ ,@@@@@@
?@@@@,    @@  @@@@@
          @        
  :@@@@@@@@@@@@@@@
@@@@@@@@    @@@@@@@@@
  @@@@@@@@@@@@@@@@    "#;

    let args: Vec<String> = env::args().collect();

    let logo = if args.len() > 1 && !args[1].trim().is_empty() {
        let (l, _h) = get_logo(&args[1])?;
        l
    } else {
        DVD_ASCII.to_string()
    };

    let logo_lines: Vec<&str> = logo.lines().collect();
    let logo_height: u16 = logo_lines.len() as u16;
    let logo_width: u16 = logo_lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0) as u16;

    let (cols, rows) = terminal::size()?;
    let mut position = Position::new(cols, rows);
    let mut direction = Direction::random();
    let mut color = Color::White;

    let mut rainbow_mode = false;
    let mut first_collision_done = false;

    loop {
        let (hit_x, hit_y) =
            position.predict_collision(&direction, logo_width, logo_height, cols, rows);

        if !first_collision_done && (hit_x || hit_y) {
            first_collision_done = true;
            rainbow_mode = true;
            direction.bounce(hit_x, hit_y);
        } else if !rainbow_mode && hit_x && hit_y {
            rainbow_mode = true;
            direction.bounce(true, true);
        } else if rainbow_mode && (hit_x || hit_y) {
            rainbow_mode = false;
            direction.bounce(hit_x, hit_y);
            color = Color::random(Some(color));
        } else if hit_x || hit_y {
            direction.bounce(hit_x, hit_y);
            color = Color::random(Some(color));
        }

        position.update(&direction);

        if rainbow_mode {
            color = Color::random(Some(color));
        }

        queue!(stdout, Clear(ClearType::All), SetForegroundColor(color))?;
        for (i, line) in logo_lines.iter().enumerate() {
            queue!(
                stdout,
                MoveTo(position.x as u16, position.y as u16 + i as u16),
                Print(*line)
            )?;
        }
        queue!(stdout, ResetColor)?;
        stdout.flush()?;

        // Compute magnitude in visual units (y is 2x because terminal cells are ~2 high : 1 wide)
        let dx = direction.dx as f32;
        let dy = direction.dy as f32;
        let mag = (dx.abs().powi(2) + (2.0 * dy.abs()).powi(2))
            .sqrt()
            .max(1.0);
        let base = if rainbow_mode {
            RAINBOW_BASE_TICK_MS
        } else {
            BASE_TICK_MS
        } as f32;
        // Multiply base by magnitude so larger per-tick displacement yields longer tick -> constant feel
        let tick = (base * mag).round().max(1.0) as u64;
        if event::poll(Duration::from_millis(tick))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.modifiers == KeyModifiers::CONTROL {
                    match key_event.code {
                        KeyCode::Char('x') => break,
                        KeyCode::Char('r') => {
                            let (cols, rows) = terminal::size()?;
                            position = Position::new(cols, rows);
                            direction = Direction::random();
                            color = Color::White;
                            rainbow_mode = false;
                            first_collision_done = false;
                            queue!(stdout, Clear(ClearType::All))?;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(())
}
