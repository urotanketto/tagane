mod viewport;

use crate::viewport::Viewport;
use crossterm::SynchronizedUpdate;
use crossterm::cursor;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
  Normal,
  Insert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
  MoveLeft,
  MoveRight,
  MoveUp,
  MoveDown,
  EnterInsertMode,
  EnterNormalMode,
  InsertChar(char),
  Quit,
}

fn normal_command(key: event::KeyCode) -> Option<Command> {
  match key {
    event::KeyCode::Char('h') => Some(Command::MoveLeft),
    event::KeyCode::Char('j') => Some(Command::MoveDown),
    event::KeyCode::Char('k') => Some(Command::MoveUp),
    event::KeyCode::Char('l') => Some(Command::MoveRight),
    event::KeyCode::Char('i') => Some(Command::EnterInsertMode),
    event::KeyCode::Char('q') => Some(Command::Quit),
    _ => None,
  }
}

fn insert_command(key: event::KeyCode) -> Option<Command> {
  match key {
    event::KeyCode::Esc => Some(Command::EnterNormalMode),
    event::KeyCode::Char(c) => Some(Command::InsertChar(c)),
    _ => None,
  }
}

fn execute_command(editor: &mut Editor, command: Command) -> ControlFlow<()> {
  match command {
    Command::Quit => return ControlFlow::Break(()),
    Command::MoveLeft => editor.move_left(),
    Command::MoveRight => editor.move_right(),
    Command::MoveUp => editor.move_up(),
    Command::MoveDown => editor.move_down(),
    Command::EnterInsertMode => editor.enter_insert_mode(),
    Command::EnterNormalMode => editor.enter_normal_mode(),
    Command::InsertChar(_) => {}
  };
  ControlFlow::Continue(())
}

struct Cursor {
  x: usize,
  y: usize,
  preferred_column: usize,
}

impl Cursor {
  fn new() -> Self {
    Self {
      x: 0,
      y: 0,
      preferred_column: 0,
    }
  }

  fn x(&self) -> usize {
    self.x
  }

  fn y(&self) -> usize {
    self.y
  }

  #[cfg(test)]
  fn preferred_column(&self) -> usize {
    self.preferred_column
  }

  fn move_right(&mut self, max_x: usize) {
    if self.x < max_x {
      self.x += 1;
      self.preferred_column = self.x;
    }
  }

  fn move_left(&mut self) {
    if self.x > 0 {
      self.x -= 1;
      self.preferred_column = self.x;
    }
  }

  fn move_to_line(&mut self, next_y: usize, max_x: usize) {
    self.y = next_y;
    self.x = self.preferred_column.min(max_x);
  }
}

struct Editor {
  content: String,
  cursor: Cursor,
  mode: Mode,
}

impl Editor {
  fn new(content: String) -> Self {
    Self {
      content,
      cursor: Cursor::new(),
      mode: Mode::Normal,
    }
  }

  fn max_column(&self, y: usize) -> Option<usize> {
    let line = self.content.lines().nth(y)?;

    Some(line.chars().count().saturating_sub(1))
  }

  fn move_right(&mut self) {
    let Some(max_x) = self.max_column(self.cursor.y()) else {
      return;
    };

    self.cursor.move_right(max_x);
  }

  fn move_left(&mut self) {
    self.cursor.move_left();
  }

  fn move_to_line(&mut self, next_y: usize) {
    let Some(max_x) = self.max_column(next_y) else {
      return;
    };

    self.cursor.move_to_line(next_y, max_x);
  }

  fn move_down(&mut self) {
    let next_y = self.cursor.y() + 1;

    self.move_to_line(next_y);
  }

  fn move_up(&mut self) {
    if self.cursor.y() == 0 {
      return;
    }

    let next_y = self.cursor.y() - 1;
    self.move_to_line(next_y);
  }

  fn enter_insert_mode(&mut self) {
    self.mode = Mode::Insert;
  }

  fn enter_normal_mode(&mut self) {
    self.mode = Mode::Normal;
  }
}

fn draw_frame(stdout: &mut io::Stdout, editor: &Editor, viewport: &Viewport) -> io::Result<()> {
  let (offset_x, offset_y) = viewport.offset();
  let (width, height) = viewport.size();

  queue!(stdout, terminal::Clear(terminal::ClearType::All))?;

  for (row, line) in editor
    .content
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
    queue!(stdout, cursor::MoveTo(0, row as u16))?;
    write!(stdout, "{visible}")?;
  }

  if let Some((screen_x, screen_y)) =
    viewport.to_screen_position(editor.cursor.x(), editor.cursor.y())
  {
    queue!(stdout, cursor::MoveTo(screen_x as u16, screen_y as u16))?;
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

  viewport.ensure_visible(editor.cursor.x(), editor.cursor.y());
  render(&mut stdout, editor, &viewport)?;

  loop {
    let input = event::read()?;

    match input {
      event::Event::Key(key) => {
        let command = match editor.mode {
          Mode::Normal => normal_command(key.code),
          Mode::Insert => insert_command(key.code),
        };

        let Some(command) = command else {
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

    viewport.ensure_visible(editor.cursor.x(), editor.cursor.y());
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
  use super::{Command, Editor, Mode, execute_command, insert_command, normal_command};
  use crossterm::event::KeyCode;
  use std::ops::ControlFlow;

  #[test]
  fn editor_initial_state() {
    let editor = Editor::new(String::from("Hello"));

    assert_eq!(editor.content, "Hello");
    assert_eq!(editor.cursor.x(), 0);
    assert_eq!(editor.cursor.y(), 0);
    assert_eq!(editor.cursor.preferred_column(), 0);
    assert_eq!(editor.mode, Mode::Normal);
  }

  #[test]
  fn enter_insert_mode() {
    let mut editor = Editor::new(String::from("Hello"));

    editor.enter_insert_mode();

    assert_eq!(editor.mode, Mode::Insert);
  }

  #[test]
  fn enter_normal_mode() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.mode = Mode::Insert;

    editor.enter_normal_mode();

    assert_eq!(editor.mode, Mode::Normal);
  }

  #[test]
  fn move_cursor_right() {
    let mut editor = Editor::new(String::from("Hello"));

    editor.move_right();

    assert_eq!(editor.cursor.x(), 1);
    assert_eq!(editor.cursor.y(), 0);
    assert_eq!(editor.content, "Hello");
  }

  #[test]
  fn move_cursor_right_at_end_of_line() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 4;
    editor.cursor.preferred_column = 4;

    editor.move_right();

    assert_eq!(editor.cursor.x(), 4);
  }

  #[test]
  fn move_cursor_right_on_single_character_line() {
    let mut editor = Editor::new(String::from("a"));

    editor.move_right();

    assert_eq!(editor.cursor.x(), 0);
  }

  #[test]
  fn move_cursor_right_on_empty_line() {
    let mut editor = Editor::new(String::from("\nHello"));

    editor.move_right();

    assert_eq!(editor.cursor.x(), 0);
  }

  #[test]
  fn move_cursor_right_in_empty_file() {
    let mut editor = Editor::new(String::from(""));

    editor.move_right();

    assert_eq!(editor.cursor.x(), 0);
  }

  #[test]
  fn move_cursor_right_within_current_line() {
    let mut editor = Editor::new(String::from("a\nHello"));
    editor.cursor.y = 1;

    editor.move_right();

    assert_eq!((editor.cursor.x(), editor.cursor.y()), (1, 1));
  }

  #[test]
  fn move_cursor_right_respects_current_line_boundary() {
    let mut editor = Editor::new(String::from("Hello\nab"));
    editor.cursor.y = 1;
    editor.cursor.x = 1;
    editor.cursor.preferred_column = 1;

    editor.move_right();

    assert_eq!((editor.cursor.x(), editor.cursor.y()), (1, 1));
  }

  #[test]
  fn move_cursor_right_updates_preferred_column() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 2;
    editor.cursor.preferred_column = 2;

    editor.move_right();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (3, 0, 3)
    );
  }

  #[test]
  fn move_cursor_right_preserves_preferred_column_at_end_of_line() {
    let mut editor = Editor::new(String::from("Hello, Tagane!\nabc\n\nHello, Tagane!"));
    editor.cursor.x = 2;
    editor.cursor.y = 1;
    editor.cursor.preferred_column = 7;

    editor.move_right();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (2, 1, 7)
    );
  }

  #[test]
  fn move_cursor_left() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 3;
    editor.cursor.preferred_column = 3;

    editor.move_left();

    assert_eq!((editor.cursor.x(), editor.cursor.y()), (2, 0));
    assert_eq!(editor.content, "Hello");
  }

  #[test]
  fn move_cursor_left_to_start_of_line() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 1;
    editor.cursor.preferred_column = 1;

    editor.move_left();

    assert_eq!((editor.cursor.x(), editor.cursor.y()), (0, 0));
  }

  #[test]
  fn move_cursor_left_at_start_of_line() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.cursor.y = 1;

    editor.move_left();

    assert_eq!((editor.cursor.x(), editor.cursor.y()), (0, 1));
  }

  #[test]
  fn move_cursor_left_updates_preferred_column() {
    let mut editor = Editor::new(String::from("Hello, Tagane!\nabc"));
    editor.cursor.x = 2;
    editor.cursor.y = 1;
    editor.cursor.preferred_column = 7;

    editor.move_left();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 1, 1)
    );
  }

  #[test]
  fn move_cursor_left_preserves_preferred_column_at_start_of_line() {
    let mut editor = Editor::new(String::from("Hello, Tagane!\n\nHello, Tagane!"));
    editor.cursor.x = 0;
    editor.cursor.y = 1;
    editor.cursor.preferred_column = 7;

    editor.move_left();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 1, 7)
    );
  }

  #[test]
  fn move_cursor_down() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.cursor.x = 2;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 2;

    editor.move_down();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (2, 1, 2)
    );
    assert_eq!(editor.content, "Hello\nWorld");
  }

  #[test]
  fn move_cursor_down_at_last_line() {
    let mut editor = Editor::new(String::from("Hello\nab"));
    editor.cursor.x = 1;
    editor.cursor.y = 1;
    editor.cursor.preferred_column = 4;

    editor.move_down();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 1, 4)
    );
  }

  #[test]
  fn move_cursor_down_in_single_line_file() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 2;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 2;

    editor.move_down();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (2, 0, 2)
    );
  }

  #[test]
  fn move_cursor_down_in_empty_file() {
    let mut editor = Editor::new(String::from(""));
    editor.cursor.x = 0;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 0;

    editor.move_down();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 0, 0)
    );
  }

  #[test]
  fn move_cursor_down_to_shorter_line() {
    let mut editor = Editor::new(String::from("Hello\nab"));
    editor.cursor.x = 4;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 4;

    editor.move_down();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 1, 4)
    );
  }

  #[test]
  fn move_cursor_down_to_empty_line() {
    let mut editor = Editor::new(String::from("Hello\n\nWorld"));
    editor.cursor.x = 4;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 4;

    editor.move_down();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 1, 4)
    )
  }

  #[test]
  fn move_cursor_down_restores_preferred_column() {
    let mut editor = Editor::new(String::from("Hello\nab\n\nWorld"));
    editor.cursor.x = 4;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 4;

    editor.move_down();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 1, 4)
    );

    editor.move_down();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 2, 4)
    );

    editor.move_down();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (4, 3, 4)
    );
  }

  #[test]
  fn move_cursor_up() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.cursor.x = 2;
    editor.cursor.y = 1;
    editor.cursor.preferred_column = 2;

    editor.move_up();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (2, 0, 2)
    );
    assert_eq!(editor.content, "Hello\nWorld");
  }

  #[test]
  fn move_cursor_up_at_first_line() {
    let mut editor = Editor::new(String::from("ab\nHello"));
    editor.cursor.x = 1;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 4;

    editor.move_up();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 0, 4)
    );
  }

  #[test]
  fn move_cursor_up_in_single_line_file() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 2;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 2;

    editor.move_up();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (2, 0, 2)
    );
  }

  #[test]
  fn move_cursor_up_in_empty_file() {
    let mut editor = Editor::new(String::from(""));
    editor.cursor.x = 0;
    editor.cursor.y = 0;
    editor.cursor.preferred_column = 0;

    editor.move_up();

    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 0, 0)
    );
  }

  #[test]
  fn move_cursor_up_restores_preferred_column() {
    let mut editor = Editor::new(String::from("Hello\nab\n\nWorld"));
    editor.cursor.x = 4;
    editor.cursor.y = 3;
    editor.cursor.preferred_column = 4;

    editor.move_up();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 2, 4)
    );

    editor.move_up();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 1, 4)
    );

    editor.move_up();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (4, 0, 4)
    );
  }

  #[test]
  fn cursor_movement_preserves_and_updates_preferred_column() {
    let mut editor = Editor::new(String::from("Hello\nab\nWorld"));
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 0, 0)
    );

    editor.move_right();
    editor.move_right();
    editor.move_right();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (3, 0, 3)
    );

    editor.move_down();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 1, 3)
    );

    editor.move_up();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (3, 0, 3)
    );

    editor.move_down();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (1, 1, 3)
    );

    editor.move_left();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 1, 0)
    );

    editor.move_down();
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (0, 2, 0)
    );
  }

  #[test]
  fn normal_command_maps_movement_keys() {
    assert_eq!(normal_command(KeyCode::Char('h')), Some(Command::MoveLeft));
    assert_eq!(normal_command(KeyCode::Char('j')), Some(Command::MoveDown));
    assert_eq!(normal_command(KeyCode::Char('k')), Some(Command::MoveUp));
    assert_eq!(normal_command(KeyCode::Char('l')), Some(Command::MoveRight));
  }

  #[test]
  fn normal_command_maps_i_to_enter_insert_mode() {
    assert_eq!(
      normal_command(KeyCode::Char('i')),
      Some(Command::EnterInsertMode)
    );
  }

  #[test]
  fn normal_command_maps_q_to_quit() {
    assert_eq!(normal_command(KeyCode::Char('q')), Some(Command::Quit));
  }

  #[test]
  fn normal_command_ignores_escape() {
    assert_eq!(normal_command(KeyCode::Esc), None);
  }

  #[test]
  fn normal_command_ignores_unbound_keys() {
    assert_eq!(normal_command(KeyCode::Char('b')), None);
  }

  #[test]
  fn insert_command_maps_escape_to_enter_normal_mode() {
    assert_eq!(insert_command(KeyCode::Esc), Some(Command::EnterNormalMode));
  }

  #[test]
  fn insert_command_maps_characters_to_insert_char() {
    for c in ['a', 'A', '1', ' ', '鑽'] {
      assert_eq!(
        insert_command(KeyCode::Char(c)),
        Some(Command::InsertChar(c))
      );
    }
  }

  #[test]
  fn insert_command_treats_normal_mode_keys_as_text() {
    for c in ['h', 'j', 'k', 'l', 'i', 'q'] {
      assert_eq!(
        insert_command(KeyCode::Char(c)),
        Some(Command::InsertChar(c))
      );
    }
  }

  #[test]
  fn insert_command_ignores_unsupported_keys() {
    assert_eq!(insert_command(KeyCode::Enter), None);
    assert_eq!(insert_command(KeyCode::Backspace), None);
    assert_eq!(insert_command(KeyCode::Left), None);
  }

  #[test]
  fn execute_command_moves_cursor_right() {
    let mut editor = Editor::new(String::from("Hello"));

    let result = execute_command(&mut editor, Command::MoveRight);

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!((editor.cursor.x(), editor.cursor.y()), (1, 0));
  }

  #[test]
  fn execute_command_moves_cursor_left() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 2;
    editor.cursor.preferred_column = 2;

    let result = execute_command(&mut editor, Command::MoveLeft);

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!((editor.cursor.x(), editor.cursor.y()), (1, 0));
  }

  #[test]
  fn execute_command_moves_cursor_up() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.cursor.y = 1;

    let result = execute_command(&mut editor, Command::MoveUp);

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!((editor.cursor.x(), editor.cursor.y()), (0, 0));
  }

  #[test]
  fn execute_command_moves_cursor_down() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));

    let result = execute_command(&mut editor, Command::MoveDown);

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!((editor.cursor.x(), editor.cursor.y()), (0, 1));
  }

  #[test]
  fn execute_command_enters_insert_mode() {
    let mut editor = Editor::new(String::from("Hello"));

    let result = execute_command(&mut editor, Command::EnterInsertMode);

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(editor.mode, Mode::Insert);
  }

  #[test]
  fn execute_command_enters_normal_mode() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.mode = Mode::Insert;

    let result = execute_command(&mut editor, Command::EnterNormalMode);

    assert_eq!(result, ControlFlow::Continue(()));
    assert_eq!(editor.mode, Mode::Normal);
  }

  #[test]
  fn execute_command_requests_quit() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.cursor.x = 2;
    editor.cursor.preferred_column = 2;

    let result = execute_command(&mut editor, Command::Quit);

    assert_eq!(result, ControlFlow::Break(()));
    assert_eq!(
      (
        editor.cursor.x(),
        editor.cursor.y(),
        editor.cursor.preferred_column()
      ),
      (2, 0, 2)
    );
    assert_eq!(editor.content, "Hello");
    assert_eq!(editor.mode, Mode::Normal);
  }
}
