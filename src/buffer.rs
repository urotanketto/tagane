pub(crate) struct Buffer {
  text: String,
}

impl Buffer {
  pub(crate) fn new(text: String) -> Self {
    Self { text }
  }

  pub(crate) fn line_char_count(&self, line_index: usize) -> Option<usize> {
    let line = self.text.lines().nth(line_index)?;

    Some(line.chars().count())
  }

  pub(crate) fn lines(&self) -> impl Iterator<Item = &str> {
    self.text.lines()
  }

  #[cfg(test)]
  pub(crate) fn as_str(&self) -> &str {
    &self.text
  }
}

#[cfg(test)]
mod tests {
  use super::Buffer;

  #[test]
  fn line_char_count_returns_character_count() {
    let buffer = Buffer::new(String::from("Hello\nTagane"));

    assert_eq!(buffer.line_char_count(0), Some(5));
    assert_eq!(buffer.line_char_count(1), Some(6));
  }

  #[test]
  fn line_char_count_counts_unicode_characters() {
    let buffer = Buffer::new(String::from("鏨"));

    assert_eq!(buffer.line_char_count(0), Some(1));
  }

  #[test]
  fn line_char_count_returns_zero_for_empty_line() {
    let buffer = Buffer::new(String::from("Hello\n\nWorld"));

    assert_eq!(buffer.line_char_count(1), Some(0));
  }

  #[test]
  fn line_char_count_returns_none_for_missing_line() {
    let buffer = Buffer::new(String::from("Hello"));

    assert_eq!(buffer.line_char_count(1), None);
  }

  #[test]
  fn line_char_count_returns_none_for_empty_buffer() {
    let buffer = Buffer::new(String::new());

    assert_eq!(buffer.line_char_count(0), None);
  }

  #[test]
  fn line_char_count_ignores_trailing_newline() {
    let buffer = Buffer::new(String::from("Hello\n"));

    assert_eq!(buffer.line_char_count(0), Some(5));
    assert_eq!(buffer.line_char_count(1), None);
  }

  #[test]
  fn lines_preserves_empty_lines() {
    let buffer = Buffer::new(String::from("Hello\n\nWorld"));

    let lines: Vec<&str> = buffer.lines().collect();

    assert_eq!(lines, vec!["Hello", "", "World"]);
  }

  #[test]
  fn lines_handles_crlf() {
    let buffer = Buffer::new(String::from("Hello\r\nWorld\r\n"));

    let lines: Vec<&str> = buffer.lines().collect();

    assert_eq!(lines, vec!["Hello", "World"]);
  }
}
