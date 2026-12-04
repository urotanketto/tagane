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

struct Editor {
  content: String,
  cursor_x: usize,
  cursor_y: usize,
}

impl Editor {
  fn new(content: String) -> Self {
    Self {
      content,
      cursor_x: 0,
      cursor_y: 0,
    }
  }
}

fn render(stdout: &mut io::Stdout, editor: &Editor) -> io::Result<()> {
  let (columns, rows) = terminal::size()?;

  queue!(stdout, terminal::Clear(terminal::ClearType::All))?;

  for (row, line) in editor.content.lines().take(rows as usize).enumerate() {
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

  queue!(
    stdout,
    cursor::MoveTo(editor.cursor_x as u16, editor.cursor_y as u16)
  )?;

  stdout.flush()?;

  Ok(())
}

fn run(editor: &Editor) -> io::Result<()> {
  let _raw_mode = RawModeGuard::new()?;
  let _alternate_screen = AlternateScreenGuard::new()?;
  let mut stdout = io::stdout();

  render(&mut stdout, editor)?;

  loop {
    let input = event::read()?;

    match input {
      event::Event::Key(key) if key.code == event::KeyCode::Char('q') => {
        break;
      }
      event::Event::Resize(_, _) => {
        render(&mut stdout, editor)?;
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

  let editor = Editor::new(content);

  if let Err(error) = run(&editor) {
    eprintln!("Error: {error}");
    std::process::exit(1);
  }
}

#[cfg(test)]
mod tests {
  use super::Editor;

  #[test]
  fn editor_initial_state() {
    let editor = Editor::new(String::from("Hello"));

    assert_eq!(editor.content, "Hello");
    assert_eq!(editor.cursor_x, 0);
    assert_eq!(editor.cursor_y, 0);
  }
}
