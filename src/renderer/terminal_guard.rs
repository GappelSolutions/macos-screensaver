use crossterm::{
    cursor::{self, MoveTo},
    queue,
    style::Print,
    terminal::{self, Clear, ClearType},
};
use std::io::{stdout, Write};

pub struct TerminalGuard {
    stdout: std::io::Stdout,
}

impl TerminalGuard {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut stdout = stdout();
        terminal::enable_raw_mode()?;
        queue!(stdout, cursor::Hide, Clear(ClearType::All))?;
        stdout.flush()?;
        Ok(Self { stdout })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = queue!(
            self.stdout,
            Clear(ClearType::All),
            MoveTo(0, 0),
            Print("Exiting..."),
            cursor::Show
        );
        let _ = terminal::disable_raw_mode();
        let _ = self.stdout.flush();
    }
}
