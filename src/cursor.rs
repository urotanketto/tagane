pub(crate) struct Cursor {
  x: usize,
  y: usize,
  preferred_column: usize,
}

impl Cursor {
  pub(crate) fn new() -> Self {
    Self {
      x: 0,
      y: 0,
      preferred_column: 0,
    }
  }

  #[cfg(test)]
  pub(crate) fn at(x: usize, y: usize, preferred_column: usize) -> Self {
    Self {
      x,
      y,
      preferred_column,
    }
  }

  pub(crate) fn x(&self) -> usize {
    self.x
  }

  pub(crate) fn y(&self) -> usize {
    self.y
  }

  #[cfg(test)]
  pub(crate) fn preferred_column(&self) -> usize {
    self.preferred_column
  }

  pub(crate) fn move_right(&mut self, max_x: usize) {
    if self.x < max_x {
      self.x += 1;
      self.preferred_column = self.x;
    }
  }

  pub(crate) fn move_left(&mut self) {
    if self.x > 0 {
      self.x -= 1;
      self.preferred_column = self.x;
    }
  }

  pub(crate) fn move_to_line(&mut self, next_y: usize, max_x: usize) {
    self.y = next_y;
    self.x = self.preferred_column.min(max_x);
  }
}
