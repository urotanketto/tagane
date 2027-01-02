#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
  MoveLeft,
  MoveRight,
  MoveUp,
  MoveDown,
  EnterInsertMode,
  EnterNormalMode,
  InsertChar(char),
  Quit,
}
