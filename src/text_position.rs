#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TextPosition {
  pub(crate) line: usize,
  pub(crate) column: usize,
}
