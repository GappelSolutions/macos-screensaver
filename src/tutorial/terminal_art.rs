// We need to bring specific modules and functions from crossterm into scope
use crossterm::{
    cursor::{self, MoveTo},
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute, queue,
    style::{self, Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};
use std::{
    io::{self, stdout, Write}, // stdout for flushing, io for general IO errors
    thread,                    // For pausing execution
    time::Duration,            // For defining pause duration
};

pub fn run_terminal_art_examples() -> io::Result<()> {
    // Function now returns a Result
    println!("\n--- Terminal Art Examples ---");
    println!("Press 'q' to quit the animation.");
    println!("(Note: Some terminals may not support all features perfectly)");

    // Get a mutable handle to the standard output
    // We need `stdout()` because we'll be flushing output manually.
    let mut stdout = stdout();

    // 1. Enter raw mode
    // Raw mode means input is read character by character without buffering,
    // and special keys like Ctrl+C might not be handled by the terminal itself.
    // It's crucial for interactive terminal applications.
    terminal::enable_raw_mode()?; // Returns a Result, so we use `?` to propagate errors

    // 2. Hide the cursor
    queue!(stdout, cursor::Hide)?;

    // 3. Clear the screen
    queue!(stdout, Clear(ClearType::All))?;

    // Initial position for our bouncing character
    let mut x = 0;
    let mut y = 0;
    let mut dx = 2; // Direction in x
    let mut dy = 1; // Direction in y

    // Get terminal size for boundaries
    let (cols, rows) = terminal::size()?;

    // Main animation loop
    loop {
        // Queue commands (writes to a buffer)
        // a. Move cursor to current position
        queue!(stdout, MoveTo(x, y))?;

        // b. Print a character with color
        queue!(
            stdout,
            SetForegroundColor(Color::Cyan),
            Print("🚀"), // Using an emoji!
            ResetColor
        )?;

        // c. Flush the buffer to the terminal
        stdout.flush()?;

        // Wait a bit
        thread::sleep(Duration::from_millis(100));

        // Clear the previous character (by printing a space)
        queue!(stdout, MoveTo(x, y), Print(" "))?;

        // Update position
        x = (x as i16 + dx) as u16;
        y = (y as i16 + dy) as u16;

        // Bounce off walls
        if x <= 0 || x >= cols - 1 {
            dx *= -1;
        }
        if y <= 0 || y >= rows - 1 {
            dy *= -1;
        }

        // Check for 'q' key press to quit
        // `event::poll` checks if an event is available without blocking.
        if event::poll(Duration::from_millis(0))? {
            // `event::read` reads the available event.
            if let Event::Key(KeyEvent {
                code: KeyCode::Char('q'),
                modifiers: KeyModifiers::SHIFT,
                ..
            }) = event::read()?
            {
                break; // Exit the loop if 'q' is pressed without modifiers
            }
        }
    }

    // Restore terminal state
    queue!(stdout, Clear(ClearType::All))?; // Clear screen one last time
    queue!(stdout, cursor::Show)?; // Show cursor again
    terminal::disable_raw_mode()?; // Exit raw mode
    stdout.flush()?;

    println!("\nAnimation finished. Thanks for watching!");
    Ok(()) // Return Ok(()) indicating success
}
