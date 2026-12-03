use crossterm::cursor;
use crossterm::event;
use crossterm::execute;
use crossterm::queue;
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

struct AlternateScreenGuard;

impl AlternateScreenGuard {
  fn new() -> io::Result<Self> {
    execute!(io::stdout(), terminal::EnterAlternateScreen)?;
    Ok(Self)
  }
}

impl Drop for AlternateScreenGuard {
  fn drop(&mut self) {
    let _ = execute!(io::stdout(), terminal::LeaveAlternateScreen);
  }
}

fn render(stdout: &mut io::Stdout, content: &str) -> io::Result<()> {
  let (columns, rows) = terminal::size()?;

  queue!(stdout, terminal::Clear(terminal::ClearType::All))?;

  for (row, line) in content.lines().take(rows as usize).enumerate() {
    let visible: String = line
      .chars()
      .take(columns as usize)
      .map(|c| {
        if c.is_ascii_graphic() || c == ' ' {
          c
        } else {
          '?'
        }
      })
      .collect();
    queue!(stdout, cursor::MoveTo(0, row as u16))?;
    write!(stdout, "{visible}")?;
  }

  queue!(stdout, cursor::MoveTo(0, 0))?;

  stdout.flush()?;

  Ok(())
}

fn run(content: &str) -> io::Result<()> {
  let _raw_mode = RawModeGuard::new()?;
  let _alternate_screen = AlternateScreenGuard::new()?;
  let mut stdout = io::stdout();

  render(&mut stdout, content)?;

  loop {
    let input = event::read()?;

    match input {
      event::Event::Key(key) if key.code == event::KeyCode::Char('q') => {
        break;
      }
      event::Event::Resize(_, _) => {
        render(&mut stdout, content)?;
      }
      _ => {}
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

  if let Err(error) = run(&content) {
    eprintln!("Error: {error}");
    std::process::exit(1);
  }
}
