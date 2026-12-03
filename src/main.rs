use crossterm::event;
use crossterm::terminal;
use std::env;
use std::fs;
use std::io;
use std::io::Write;

struct RawModeGuard;

impl RawModeGuard {
  fn new() -> io::Result<Self> {
    terminal::enable_raw_mode()?;
    Ok(Self)
  }
}

impl Drop for RawModeGuard {
  fn drop(&mut self) {
    let _ = terminal::disable_raw_mode();
  }
}

fn run() -> io::Result<()> {
  let _raw_mode = RawModeGuard::new()?;
  let mut stdout = io::stdout();

  loop {
    let input = event::read()?;

    if let event::Event::Key(key) = input {
      if key.code == event::KeyCode::Char('q') {
        break;
      }
      write!(stdout, "{key:?}\r\n")?;
      stdout.flush()?;
    }
  }

  Ok(())
}

fn main() {
  let filename = match env::args().nth(1) {
    Some(path) => path,
    None => {
      eprintln!("Error: No file specified");
      std::process::exit(1);
    }
  };

  let content = match fs::read_to_string(&filename) {
    Ok(text) => text,
    Err(error) => {
      eprintln!("Error: Failed to read '{filename}': {error}");
      std::process::exit(1);
    }
  };

  print!("{content}");
  if let Err(error) = io::stdout().flush() {
    eprintln!("Error: Failed to flush stdout: {error}");
    std::process::exit(1);
  }

  if let Err(error) = run() {
    eprintln!("Error: {error}");
    std::process::exit(1);
  }
}
