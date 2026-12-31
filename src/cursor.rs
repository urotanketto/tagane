use crate::text_position::TextPosition;

pub(crate) struct Cursor {
  position: TextPosition,
  preferred_column: usize,
}

impl Cursor {
  pub(crate) fn new() -> Self {
    Self {
      position: TextPosition { line: 0, column: 0 },
      preferred_column: 0,
    }
  }

  #[cfg(test)]
  fn at(position: TextPosition, preferred_column: usize) -> Self {
    Self {
      position,
      preferred_column,
    }
  }

  pub(crate) fn position(&self) -> TextPosition {
    self.position
  }

  #[cfg(test)]
  pub(crate) fn preferred_column(&self) -> usize {
    self.preferred_column
  }

  pub(crate) fn move_right(&mut self, max_column: usize) {
    if self.position.column < max_column {
      self.position.column += 1;
      self.preferred_column = self.position.column;
    }
  }

  pub(crate) fn move_left(&mut self) {
    if self.position.column > 0 {
      self.position.column -= 1;
      self.preferred_column = self.position.column;
    }
  }

  pub(crate) fn move_to_line(&mut self, target_line: usize, max_column: usize) {
    self.position.line = target_line;
    self.position.column = self.preferred_column.min(max_column);
  }
}

#[cfg(test)]
mod tests {
  use super::Cursor;
  use crate::text_position::TextPosition;

  #[test]
  fn cursor_initial_state() {
    let cursor = Cursor::new();

    assert_eq!(cursor.position(), TextPosition { line: 0, column: 0 });
    assert_eq!(cursor.preferred_column(), 0);
  }

  #[test]
  fn move_right_updates_position_and_preferred_column() {
    let mut cursor = Cursor::at(TextPosition { line: 1, column: 2 }, 2);

    cursor.move_right(3);

    assert_eq!(cursor.position(), TextPosition { line: 1, column: 3 });
    assert_eq!(cursor.preferred_column(), 3);
  }

  #[test]
  fn move_right_preserves_state_at_max_column() {
    let mut cursor = Cursor::at(TextPosition { line: 1, column: 2 }, 7);

    cursor.move_right(2);

    assert_eq!(cursor.position(), TextPosition { line: 1, column: 2 });
    assert_eq!(cursor.preferred_column(), 7);
  }

  #[test]
  fn move_left_updates_position_and_preferred_column() {
    let mut cursor = Cursor::at(TextPosition { line: 1, column: 2 }, 7);

    cursor.move_left();

    assert_eq!(cursor.position(), TextPosition { line: 1, column: 1 });
    assert_eq!(cursor.preferred_column(), 1);
  }

  #[test]
  fn move_left_preserves_state_at_start_of_line() {
    let mut cursor = Cursor::at(TextPosition { line: 1, column: 0 }, 7);

    cursor.move_left();

    assert_eq!(cursor.position(), TextPosition { line: 1, column: 0 });
    assert_eq!(cursor.preferred_column(), 7);
  }

  #[test]
  fn move_to_line_preserves_preferred_column() {
    let mut cursor = Cursor::at(TextPosition { line: 0, column: 3 }, 3);

    cursor.move_to_line(1, 5);

    assert_eq!(cursor.position(), TextPosition { line: 1, column: 3 });
    assert_eq!(cursor.preferred_column(), 3);
  }

  #[test]
  fn move_to_line_clamps_to_max_column() {
    let mut cursor = Cursor::at(TextPosition { line: 0, column: 4 }, 4);

    cursor.move_to_line(1, 1);

    assert_eq!(cursor.position(), TextPosition { line: 1, column: 1 });
    assert_eq!(cursor.preferred_column(), 4);
  }

  #[test]
  fn move_to_line_restores_preferred_column() {
    let mut cursor = Cursor::at(TextPosition { line: 1, column: 1 }, 4);

    cursor.move_to_line(2, 6);

    assert_eq!(cursor.position(), TextPosition { line: 2, column: 4 });
    assert_eq!(cursor.preferred_column(), 4);
  }
}
