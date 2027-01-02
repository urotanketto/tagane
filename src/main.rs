mod buffer;
mod command;
mod cursor;
mod editor;
mod input;
mod text_position;
mod viewport;

use crate::command::Command;
use crate::editor::Editor;
use crate::input::command_for_key;
use crate::viewport::Viewport;
use crossterm::SynchronizedUpdate;
use crossterm::cursor as terminal_cursor;
use crossterm::event;
use crossterm::execute;
use crossterm::queue;
use crossterm::terminal;
use std::env;
use std::fs;
use std::io;
use std::io::Write;
use std::ops::ControlFlow;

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

fn execute_command(editor: &mut Editor, command: Command) -> ControlFlow<()> {
  match command {
    Command::Editor(command) => editor.execute(command),
    Command::Quit => return ControlFlow::Break(()),
  }

  ControlFlow::Continue(())
}

fn draw_frame(stdout: &mut io::Stdout, editor: &Editor, viewport: &Viewport) -> io::Result<()> {
  let (offset_x, offset_y) = viewport.offset();
  let (width, height) = viewport.size();

  queue!(stdout, terminal::Clear(terminal::ClearType::All))?;

  for (row, line) in editor
    .buffer()
    .lines()
    .skip(offset_y)
    .take(height)
    .enumerate()
  {
    let visible: String = line
      .chars()
      .skip(offset_x)
      .take(width)
      .map(|c| {
        if c.is_ascii_graphic() || c == ' ' {
          c
        } else {
          '?'
        }
      })
      .collect();
    queue!(stdout, terminal_cursor::MoveTo(0, row as u16))?;
    write!(stdout, "{visible}")?;
  }

  if let Some(position) = viewport.to_screen_position(editor.cursor().position()) {
    queue!(
      stdout,
      terminal_cursor::MoveTo(position.x as u16, position.y as u16)
    )?;
  }

  Ok(())
}

fn render(stdout: &mut io::Stdout, editor: &Editor, viewport: &Viewport) -> io::Result<()> {
  stdout.sync_update(|stdout| draw_frame(stdout, editor, viewport))?
}

fn run(editor: &mut Editor) -> io::Result<()> {
  let _raw_mode = RawModeGuard::new()?;
  let _alternate_screen = AlternateScreenGuard::new()?;
  let mut stdout = io::stdout();
  let (columns, rows) = terminal::size()?;
  let mut viewport = Viewport::new(usize::from(columns), usize::from(rows));

  viewport.ensure_visible(editor.cursor().position());
  render(&mut stdout, editor, &viewport)?;

  loop {
    let input = event::read()?;

    match input {
      event::Event::Key(key) => {
        let Some(command) = command_for_key(editor.mode(), key) else {
          continue;
        };

        let result = execute_command(editor, command);

        if let ControlFlow::Break(()) = result {
          break;
        }
      }

      event::Event::Resize(columns, rows) => {
        viewport.resize(usize::from(columns), usize::from(rows));
      }
      _ => {
        continue;
      }
    }

    viewport.ensure_visible(editor.cursor().position());
    render(&mut stdout, editor, &viewport)?;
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

  let mut editor = Editor::new(content);

  if let Err(error) = run(&mut editor) {
    eprintln!("Error: {error}");
    std::process::exit(1);
  }
}

#[cfg(test)]
mod tests {
  use super::execute_command;
  use crate::command::{Command, EditorCommand};
  use crate::editor::{Editor, Mode};
  use crate::text_position::TextPosition;
  use std::ops::ControlFlow;

  #[test]
  fn execute_command_moves_cursor_right() {
    let mut editor = Editor::new(String::from("Hello"));

    let result = execute_command(&mut editor, Command::Editor(EditorCommand::MoveRight));

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 1 }
    );
  }

  #[test]
  fn execute_command_moves_cursor_left() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.move_right();
    editor.move_right();

    let result = execute_command(&mut editor, Command::Editor(EditorCommand::MoveLeft));

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 1 }
    );
  }

  #[test]
  fn execute_command_moves_cursor_up() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.move_down();

    let result = execute_command(&mut editor, Command::Editor(EditorCommand::MoveUp));

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 0 }
    );
  }

  #[test]
  fn execute_command_moves_cursor_down() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));

    let result = execute_command(&mut editor, Command::Editor(EditorCommand::MoveDown));

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 0 }
    );
  }

  #[test]
  fn execute_command_enters_insert_mode() {
    let mut editor = Editor::new(String::from("Hello"));

    let result = execute_command(&mut editor, Command::Editor(EditorCommand::EnterInsertMode));

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(editor.mode(), Mode::Insert);
  }

  #[test]
  fn execute_command_enters_normal_mode() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.enter_insert_mode();

    let result = execute_command(&mut editor, Command::Editor(EditorCommand::EnterNormalMode));

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(editor.mode(), Mode::Normal);
  }

  #[test]
  fn execute_command_requests_quit() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.move_right();
    editor.move_right();

    let result = execute_command(&mut editor, Command::Quit);

    assert_eq!(result, ControlFlow::Break(()));
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 2 }
    );
    assert_eq!(editor.cursor().preferred_column(), 2);
    assert_eq!(editor.buffer().as_str(), "Hello");
    assert_eq!(editor.mode(), Mode::Normal);
  }
}
