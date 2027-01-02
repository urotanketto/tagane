#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
  Editor(EditorCommand),
  Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EditorCommand {
  MoveLeft,
  MoveRight,
  MoveUp,
  MoveDown,
  EnterInsertMode,
  EnterNormalMode,
  InsertChar(char),
}
