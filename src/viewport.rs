use crate::text_position::TextPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScreenPosition {
  pub(crate) x: usize,
  pub(crate) y: usize,
}

pub(crate) struct Viewport {
  offset_x: usize,
  offset_y: usize,
  width: usize,
  height: usize,
}

impl Viewport {
  pub(crate) fn new(width: usize, height: usize) -> Self {
    Self {
      offset_x: 0,
      offset_y: 0,
      width,
      height,
    }
  }

  pub(crate) fn offset(&self) -> (usize, usize) {
    (self.offset_x, self.offset_y)
  }

  pub(crate) fn size(&self) -> (usize, usize) {
    (self.width, self.height)
  }

  pub(crate) fn resize(&mut self, width: usize, height: usize) {
    self.width = width;
    self.height = height;
  }

  fn contains(&self, position: TextPosition) -> bool {
    position.column >= self.offset_x
      && position.line >= self.offset_y
      && position.column - self.offset_x < self.width
      && position.line - self.offset_y < self.height
  }

  fn adjusted_offset(offset: usize, position: usize, size: usize) -> usize {
    if size == 0 {
      return offset;
    }

    if position < offset {
      position
    } else if position - offset >= size {
      position - (size - 1)
    } else {
      offset
    }
  }

  pub(crate) fn ensure_visible(&mut self, position: TextPosition) {
    if self.width == 0 || self.height == 0 {
      return;
    }

    self.offset_x = Self::adjusted_offset(self.offset_x, position.column, self.width);
    self.offset_y = Self::adjusted_offset(self.offset_y, position.line, self.height);
  }

  pub(crate) fn to_screen_position(&self, position: TextPosition) -> Option<ScreenPosition> {
    if !self.contains(position) {
      return None;
    }

    Some(ScreenPosition {
      x: position.column - self.offset_x,
      y: position.line - self.offset_y,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::{ScreenPosition, Viewport};
  use crate::text_position::TextPosition;

  #[test]
  fn viewport_initial_state() {
    let width = 10;
    let height = 15;
    let viewport = Viewport::new(width, height);

    assert_eq!(
      (
        viewport.offset_x,
        viewport.offset_y,
        viewport.width,
        viewport.height
      ),
      (0, 0, width, height)
    );
  }

  #[test]
  fn viewport_resize_updates_size() {
    let mut viewport = Viewport::new(5, 4);

    viewport.resize(8, 6);

    assert_eq!(viewport.size(), (8, 6));
  }

  #[test]
  fn viewport_resize_preserves_offset() {
    let mut viewport = Viewport::new(5, 4);
    let position = TextPosition { line: 4, column: 6 };

    viewport.ensure_visible(position);

    assert_eq!(viewport.offset(), (2, 1));
    assert!(viewport.contains(position));

    viewport.resize(3, 2);

    assert_eq!(viewport.size(), (3, 2));
    assert_eq!(viewport.offset(), (2, 1));
  }

  #[test]
  fn viewport_resize_with_zero_width() {
    let mut viewport = Viewport::new(5, 4);

    viewport.resize(0, 6);

    assert_eq!(viewport.size(), (0, 6));
  }

  #[test]
  fn viewport_resize_with_zero_height() {
    let mut viewport = Viewport::new(5, 4);

    viewport.resize(8, 0);

    assert_eq!(viewport.size(), (8, 0));
  }

  #[test]
  fn viewport_contains_respects_boundaries() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    assert!(viewport.contains(TextPosition { line: 2, column: 4 }));
    assert!(viewport.contains(TextPosition { line: 1, column: 2 }));
    assert!(viewport.contains(TextPosition { line: 4, column: 6 }));
    assert!(!viewport.contains(TextPosition { line: 2, column: 1 }));
    assert!(!viewport.contains(TextPosition { line: 2, column: 7 }));
    assert!(!viewport.contains(TextPosition { line: 0, column: 4 }));
    assert!(!viewport.contains(TextPosition { line: 5, column: 4 }));
  }

  #[test]
  fn viewport_contains_with_zero_width() {
    let viewport = Viewport::new(0, 4);

    assert!(!viewport.contains(TextPosition { line: 2, column: 0 }));
  }

  #[test]
  fn viewport_contains_with_zero_height() {
    let viewport = Viewport::new(5, 0);

    assert!(!viewport.contains(TextPosition { line: 0, column: 3 }));
  }

  #[test]
  fn viewport_contains_near_maximum_coordinate() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = usize::MAX - 2;

    assert!(viewport.contains(TextPosition {
      line: 0,
      column: usize::MAX
    }));
  }

  #[test]
  fn viewport_ensure_visible_preserves_offset_when_inside() {
    let mut viewport = Viewport::new(5, 4);
    let position = TextPosition { line: 2, column: 4 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 1));
    assert!(viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_left() {
    let mut viewport = Viewport::new(5, 4);
    let position = TextPosition { line: 2, column: 1 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (1, 1));
    assert!(viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_right() {
    let mut viewport = Viewport::new(5, 4);
    let position = TextPosition { line: 2, column: 7 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (3, 1));
    assert!(viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_up() {
    let mut viewport = Viewport::new(5, 4);
    let position = TextPosition { line: 0, column: 4 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 0));
    assert!(viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_down() {
    let mut viewport = Viewport::new(5, 4);
    let position = TextPosition { line: 5, column: 4 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 2));
    assert!(viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_both_axes() {
    let mut viewport = Viewport::new(5, 4);
    let position = TextPosition { line: 6, column: 8 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (4, 3));
    assert!(viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_with_zero_width() {
    let mut viewport = Viewport::new(0, 4);
    let position = TextPosition { line: 6, column: 8 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 1));
    assert!(!viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (0, 4));
  }

  #[test]
  fn viewport_ensure_visible_with_zero_height() {
    let mut viewport = Viewport::new(5, 0);
    let position = TextPosition { line: 6, column: 8 };
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(position);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 1));
    assert!(!viewport.contains(position));
    assert_eq!((viewport.width, viewport.height), (5, 0));
  }

  #[test]
  fn viewport_to_screen_position_converts_visible_positions() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 2, column: 4 }),
      Some(ScreenPosition { x: 2, y: 1 })
    );
    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 1, column: 2 }),
      Some(ScreenPosition { x: 0, y: 0 })
    );
    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 4, column: 6 }),
      Some(ScreenPosition { x: 4, y: 3 })
    );
  }

  #[test]
  fn viewport_to_screen_position_rejects_outside_positions() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 2, column: 1 }),
      None
    );
    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 2, column: 7 }),
      None
    );
    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 0, column: 4 }),
      None
    );
    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 5, column: 4 }),
      None
    );
  }

  #[test]
  fn viewport_to_screen_position_with_zero_width() {
    let viewport = Viewport::new(0, 4);

    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 2, column: 0 }),
      None
    );
  }

  #[test]
  fn viewport_to_screen_position_with_zero_height() {
    let viewport = Viewport::new(5, 0);

    assert_eq!(
      viewport.to_screen_position(TextPosition { line: 0, column: 3 }),
      None
    );
  }
}
