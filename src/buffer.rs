pub(crate) struct Buffer {
  text: String,
}

impl Buffer {
  pub(crate) fn new(text: String) -> Self {
    Self { text }
  }

  pub(crate) fn line_char_count(&self, y: usize) -> Option<usize> {
    let line = self.text.lines().nth(y)?;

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
