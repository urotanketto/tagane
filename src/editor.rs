use crate::buffer::Buffer;
use crate::command::EditorCommand;
use crate::cursor::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
  Normal,
  Insert,
}

pub(crate) struct Editor {
  buffer: Buffer,
  cursor: Cursor,
  mode: Mode,
}

impl Editor {
  pub(crate) fn new(content: String) -> Self {
    Self {
      buffer: Buffer::new(content),
      cursor: Cursor::new(),
      mode: Mode::Normal,
    }
  }

  pub(crate) fn buffer(&self) -> &Buffer {
    &self.buffer
  }

  pub(crate) fn cursor(&self) -> &Cursor {
    &self.cursor
  }

  pub(crate) fn mode(&self) -> Mode {
    self.mode
  }

  pub(crate) fn execute(&mut self, command: EditorCommand) {
    match command {
      EditorCommand::MoveLeft => self.move_left(),
      EditorCommand::MoveRight => self.move_right(),
      EditorCommand::MoveUp => self.move_up(),
      EditorCommand::MoveDown => self.move_down(),
      EditorCommand::EnterInsertMode => self.enter_insert_mode(),
      EditorCommand::EnterNormalMode => self.enter_normal_mode(),
      EditorCommand::InsertChar(_) => {}
    }
  }

  fn max_column(&self, line_index: usize) -> Option<usize> {
    let count = self.buffer.line_char_count(line_index)?;

    Some(count.saturating_sub(1))
  }

  pub(crate) fn move_right(&mut self) {
    let Some(max_column) = self.max_column(self.cursor.position().line) else {
      return;
    };

    self.cursor.move_right(max_column);
  }

  pub(crate) fn move_left(&mut self) {
    self.cursor.move_left();
  }

  fn move_to_line(&mut self, target_line: usize) {
    let Some(max_column) = self.max_column(target_line) else {
      return;
    };

    self.cursor.move_to_line(target_line, max_column);
  }

  pub(crate) fn move_down(&mut self) {
    let target_line = self.cursor.position().line + 1;

    self.move_to_line(target_line);
  }

  pub(crate) fn move_up(&mut self) {
    if self.cursor.position().line == 0 {
      return;
    }

    let target_line = self.cursor.position().line - 1;
    self.move_to_line(target_line);
  }

  pub(crate) fn enter_insert_mode(&mut self) {
    self.mode = Mode::Insert;
  }

  pub(crate) fn enter_normal_mode(&mut self) {
    self.mode = Mode::Normal;
  }
}

#[cfg(test)]
mod tests {
  use super::{Editor, Mode};
  use crate::text_position::TextPosition;

  #[test]
  fn editor_initial_state() {
    let editor = Editor::new(String::from("Hello"));

    assert_eq!(editor.buffer().as_str(), "Hello");
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 0);
    assert_eq!(editor.mode(), Mode::Normal);
  }

  #[test]
  fn enter_insert_mode() {
    let mut editor = Editor::new(String::from("Hello"));

    editor.enter_insert_mode();

    assert_eq!(editor.mode(), Mode::Insert);
  }

  #[test]
  fn enter_normal_mode() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.enter_insert_mode();
    assert_eq!(editor.mode(), Mode::Insert);

    editor.enter_normal_mode();

    assert_eq!(editor.mode(), Mode::Normal);
  }

  #[test]
  fn move_cursor_right() {
    let mut editor = Editor::new(String::from("Hello"));

    editor.move_right();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 1 }
    );
    assert_eq!(editor.buffer().as_str(), "Hello");
  }

  #[test]
  fn move_cursor_right_at_end_of_line() {
    let mut editor = Editor::new(String::from("Hello"));
    for _ in 0..4 {
      editor.move_right();
    }
    assert_eq!(editor.cursor().position().column, 4);

    editor.move_right();

    assert_eq!(editor.cursor().position().column, 4);
  }

  #[test]
  fn move_cursor_right_on_single_character_line() {
    let mut editor = Editor::new(String::from("a"));

    editor.move_right();

    assert_eq!(editor.cursor().position().column, 0);
  }

  #[test]
  fn move_cursor_right_on_empty_line() {
    let mut editor = Editor::new(String::from("\nHello"));

    editor.move_right();

    assert_eq!(editor.cursor().position().column, 0);
  }

  #[test]
  fn move_cursor_right_in_empty_file() {
    let mut editor = Editor::new(String::from(""));

    editor.move_right();

    assert_eq!(editor.cursor().position().column, 0);
  }

  #[test]
  fn move_cursor_right_within_current_line() {
    let mut editor = Editor::new(String::from("a\nHello"));
    editor.move_down();

    editor.move_right();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
  }

  #[test]
  fn move_cursor_right_respects_current_line_boundary() {
    let mut editor = Editor::new(String::from("Hello\nab"));
    editor.move_down();
    editor.move_right();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );

    editor.move_right();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
  }

  #[test]
  fn move_cursor_right_preserves_preferred_column_at_end_of_line() {
    let mut editor = Editor::new(String::from("Hello\nabc\nWorld"));
    for _ in 0..3 {
      editor.move_right();
    }
    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 2 }
    );

    editor.move_right();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 2 }
    );

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 2, column: 3 }
    );
  }

  #[test]
  fn move_cursor_left() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.move_right();
    editor.move_right();
    editor.move_right();

    editor.move_left();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 2 }
    );
    assert_eq!(editor.buffer().as_str(), "Hello");
  }

  #[test]
  fn move_cursor_left_to_start_of_line() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.move_right();
    assert_eq!(editor.cursor().position().column, 1);

    editor.move_left();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 0 }
    );
  }

  #[test]
  fn move_cursor_left_at_start_of_line() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.move_down();

    editor.move_left();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 0 }
    );
  }

  #[test]
  fn move_cursor_left_updates_preferred_column() {
    let mut editor = Editor::new(String::from("Hello\nabc\nWorld"));
    for _ in 0..3 {
      editor.move_right();
    }
    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 2 }
    );

    editor.move_left();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 2, column: 1 }
    );
  }

  #[test]
  fn move_cursor_left_preserves_preferred_column_at_start_of_line() {
    let mut editor = Editor::new(String::from("Hello\n\nWorld"));
    for _ in 0..3 {
      editor.move_right();
    }
    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 0 }
    );

    editor.move_left();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 0 }
    );

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 2, column: 3 }
    );
  }

  #[test]
  fn move_cursor_down() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.move_right();
    editor.move_right();

    editor.move_down();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 2 }
    );
    assert_eq!(editor.cursor().preferred_column(), 2);
    assert_eq!(editor.buffer().as_str(), "Hello\nWorld");
  }

  #[test]
  fn move_cursor_down_at_last_line() {
    let mut editor = Editor::new(String::from("Hello\nab"));
    for _ in 0..4 {
      editor.move_right();
    }
    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);

    editor.move_down();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);
  }

  #[test]
  fn move_cursor_down_in_single_line_file() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.move_right();
    editor.move_right();

    editor.move_down();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 2 }
    );
    assert_eq!(editor.cursor().preferred_column(), 2);
  }

  #[test]
  fn move_cursor_down_in_empty_file() {
    let mut editor = Editor::new(String::from(""));

    editor.move_down();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 0);
  }

  #[test]
  fn move_cursor_down_to_shorter_line() {
    let mut editor = Editor::new(String::from("Hello\nab"));
    for _ in 0..4 {
      editor.move_right();
    }

    editor.move_down();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);
  }

  #[test]
  fn move_cursor_down_to_empty_line() {
    let mut editor = Editor::new(String::from("Hello\n\nWorld"));
    for _ in 0..4 {
      editor.move_right();
    }

    editor.move_down();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);
  }

  #[test]
  fn move_cursor_down_restores_preferred_column() {
    let mut editor = Editor::new(String::from("Hello\nab\n\nWorld"));
    for _ in 0..4 {
      editor.move_right();
    }

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 2, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 3, column: 4 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);
  }

  #[test]
  fn move_cursor_up() {
    let mut editor = Editor::new(String::from("Hello\nWorld"));
    editor.move_right();
    editor.move_right();
    editor.move_down();
    assert_eq!(editor.cursor().position().line, 1);

    editor.move_up();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 2 }
    );
    assert_eq!(editor.cursor().preferred_column(), 2);
    assert_eq!(editor.buffer().as_str(), "Hello\nWorld");
  }

  #[test]
  fn move_cursor_up_at_first_line() {
    let mut editor = Editor::new(String::from("ab\nHello"));
    editor.move_down();
    for _ in 0..4 {
      editor.move_right();
    }
    editor.move_up();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);

    editor.move_up();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);
  }

  #[test]
  fn move_cursor_up_in_single_line_file() {
    let mut editor = Editor::new(String::from("Hello"));
    editor.move_right();
    editor.move_right();

    editor.move_up();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 2 }
    );
    assert_eq!(editor.cursor().preferred_column(), 2);
  }

  #[test]
  fn move_cursor_up_in_empty_file() {
    let mut editor = Editor::new(String::from(""));

    editor.move_up();

    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 0);
  }

  #[test]
  fn move_cursor_up_restores_preferred_column() {
    let mut editor = Editor::new(String::from("Hello\nab\n\nWorld"));
    editor.move_down();
    editor.move_down();
    editor.move_down();
    for _ in 0..4 {
      editor.move_right();
    }

    editor.move_up();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 2, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);

    editor.move_up();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);

    editor.move_up();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 4 }
    );
    assert_eq!(editor.cursor().preferred_column(), 4);
  }

  #[test]
  fn cursor_movement_preserves_and_updates_preferred_column() {
    let mut editor = Editor::new(String::from("Hello\nab\nWorld"));
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 0);

    editor.move_right();
    editor.move_right();
    editor.move_right();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 3 }
    );
    assert_eq!(editor.cursor().preferred_column(), 3);

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 3);

    editor.move_up();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 0, column: 3 }
    );
    assert_eq!(editor.cursor().preferred_column(), 3);

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 1 }
    );
    assert_eq!(editor.cursor().preferred_column(), 3);

    editor.move_left();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 1, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 0);

    editor.move_down();
    assert_eq!(
      editor.cursor().position(),
      TextPosition { line: 2, column: 0 }
    );
    assert_eq!(editor.cursor().preferred_column(), 0);
  }
}
