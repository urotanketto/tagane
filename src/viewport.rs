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

  fn contains(&self, x: usize, y: usize) -> bool {
    x >= self.offset_x
      && y >= self.offset_y
      && x - self.offset_x < self.width
      && y - self.offset_y < self.height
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

  pub(crate) fn ensure_visible(&mut self, x: usize, y: usize) {
    if self.width == 0 || self.height == 0 {
      return;
    }

    self.offset_x = Self::adjusted_offset(self.offset_x, x, self.width);
    self.offset_y = Self::adjusted_offset(self.offset_y, y, self.height);
  }

  pub(crate) fn to_screen_position(&self, x: usize, y: usize) -> Option<ScreenPosition> {
    if !self.contains(x, y) {
      return None;
    }

    Some(ScreenPosition {
      x: x - self.offset_x,
      y: y - self.offset_y,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::{ScreenPosition, Viewport};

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
    viewport.ensure_visible(6, 4);

    assert_eq!(viewport.offset(), (2, 1));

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

    assert!(viewport.contains(4, 2));
    assert!(viewport.contains(2, 1));
    assert!(viewport.contains(6, 4));
    assert!(!viewport.contains(1, 2));
    assert!(!viewport.contains(7, 2));
    assert!(!viewport.contains(4, 0));
    assert!(!viewport.contains(4, 5));
  }

  #[test]
  fn viewport_contains_with_zero_width() {
    let viewport = Viewport::new(0, 4);

    assert!(!viewport.contains(0, 2));
  }

  #[test]
  fn viewport_contains_with_zero_height() {
    let viewport = Viewport::new(5, 0);

    assert!(!viewport.contains(3, 0));
  }

  #[test]
  fn viewport_contains_near_maximum_coordinate() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = usize::MAX - 2;

    assert!(viewport.contains(usize::MAX, 0));
  }

  #[test]
  fn viewport_ensure_visible_preserves_offset_when_inside() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(4, 2);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 1));
    assert!(viewport.contains(4, 2));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_left() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(1, 2);

    assert_eq!((viewport.offset_x, viewport.offset_y), (1, 1));
    assert!(viewport.contains(1, 2));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_right() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(7, 2);

    assert_eq!((viewport.offset_x, viewport.offset_y), (3, 1));
    assert!(viewport.contains(7, 2));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_up() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(4, 0);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 0));
    assert!(viewport.contains(4, 0));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_down() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(4, 5);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 2));
    assert!(viewport.contains(4, 5));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_scrolls_both_axes() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(8, 6);

    assert_eq!((viewport.offset_x, viewport.offset_y), (4, 3));
    assert!(viewport.contains(8, 6));
    assert_eq!((viewport.width, viewport.height), (5, 4));
  }

  #[test]
  fn viewport_ensure_visible_with_zero_width() {
    let mut viewport = Viewport::new(0, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(8, 6);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 1));
    assert!(!viewport.contains(8, 6));
    assert_eq!((viewport.width, viewport.height), (0, 4));
  }

  #[test]
  fn viewport_ensure_visible_with_zero_height() {
    let mut viewport = Viewport::new(5, 0);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    viewport.ensure_visible(8, 6);

    assert_eq!((viewport.offset_x, viewport.offset_y), (2, 1));
    assert!(!viewport.contains(8, 6));
    assert_eq!((viewport.width, viewport.height), (5, 0));
  }

  #[test]
  fn viewport_to_screen_position_converts_visible_positions() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    assert_eq!(
      viewport.to_screen_position(4, 2),
      Some(ScreenPosition { x: 2, y: 1 })
    );
    assert_eq!(
      viewport.to_screen_position(2, 1),
      Some(ScreenPosition { x: 0, y: 0 })
    );
    assert_eq!(
      viewport.to_screen_position(6, 4),
      Some(ScreenPosition { x: 4, y: 3 })
    );
  }

  #[test]
  fn viewport_to_screen_position_rejects_outside_positions() {
    let mut viewport = Viewport::new(5, 4);
    viewport.offset_x = 2;
    viewport.offset_y = 1;

    assert_eq!(viewport.to_screen_position(1, 2), None);
    assert_eq!(viewport.to_screen_position(7, 2), None);
    assert_eq!(viewport.to_screen_position(4, 0), None);
    assert_eq!(viewport.to_screen_position(4, 5), None);
  }

  #[test]
  fn viewport_to_screen_position_with_zero_width() {
    let viewport = Viewport::new(0, 4);

    assert_eq!(viewport.to_screen_position(0, 2), None);
  }

  #[test]
  fn viewport_to_screen_position_with_zero_height() {
    let viewport = Viewport::new(5, 0);

    assert_eq!(viewport.to_screen_position(3, 0), None);
  }
}
