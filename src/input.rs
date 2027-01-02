use crate::command::{Command, EditorCommand};
use crate::editor::Mode;
use crossterm::event;

pub(crate) fn command_for_key(mode: Mode, key: event::KeyEvent) -> Option<Command> {
  if key.is_release() {
    return None;
  }

  match mode {
    Mode::Normal => normal_command(key.code),
    Mode::Insert => insert_command(key.code),
  }
}

fn normal_command(key: event::KeyCode) -> Option<Command> {
  match key {
    event::KeyCode::Char('h') => Some(Command::Editor(EditorCommand::MoveLeft)),
    event::KeyCode::Char('j') => Some(Command::Editor(EditorCommand::MoveDown)),
    event::KeyCode::Char('k') => Some(Command::Editor(EditorCommand::MoveUp)),
    event::KeyCode::Char('l') => Some(Command::Editor(EditorCommand::MoveRight)),
    event::KeyCode::Char('i') => Some(Command::Editor(EditorCommand::EnterInsertMode)),
    event::KeyCode::Char('q') => Some(Command::Quit),
    _ => None,
  }
}

fn insert_command(key: event::KeyCode) -> Option<Command> {
  match key {
    event::KeyCode::Esc => Some(Command::Editor(EditorCommand::EnterNormalMode)),
    event::KeyCode::Char(c) => Some(Command::Editor(EditorCommand::InsertChar(c))),
    _ => None,
  }
}

#[cfg(test)]
mod tests {
  use super::{command_for_key, insert_command, normal_command};
  use crate::command::{Command, EditorCommand};
  use crate::editor::Mode;
  use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

  #[test]
  fn command_for_key_maps_q_to_quit_in_normal_mode() {
    let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);

    assert_eq!(command_for_key(Mode::Normal, key), Some(Command::Quit));
  }

  #[test]
  fn command_for_key_maps_q_to_insert_char_in_insert_mode() {
    let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);

    assert_eq!(
      command_for_key(Mode::Insert, key),
      Some(Command::Editor(EditorCommand::InsertChar('q')))
    );
  }

  #[test]
  fn command_for_key_ignores_release_in_normal_mode() {
    let key = KeyEvent::new_with_kind(
      KeyCode::Char('l'),
      KeyModifiers::NONE,
      KeyEventKind::Release,
    );

    assert_eq!(command_for_key(Mode::Normal, key), None);
  }

  #[test]
  fn command_for_key_ignores_release_in_insert_mode() {
    let key = KeyEvent::new_with_kind(
      KeyCode::Char('i'),
      KeyModifiers::NONE,
      KeyEventKind::Release,
    );

    assert_eq!(command_for_key(Mode::Insert, key), None);
  }

  #[test]
  fn command_for_key_accepts_repeat_in_normal_mode() {
    let key = KeyEvent::new_with_kind(KeyCode::Char('l'), KeyModifiers::NONE, KeyEventKind::Repeat);

    assert_eq!(
      command_for_key(Mode::Normal, key),
      Some(Command::Editor(EditorCommand::MoveRight))
    );
  }

  #[test]
  fn command_for_key_accepts_repeat_in_insert_mode() {
    let key = KeyEvent::new_with_kind(KeyCode::Char('i'), KeyModifiers::NONE, KeyEventKind::Repeat);

    assert_eq!(
      command_for_key(Mode::Insert, key),
      Some(Command::Editor(EditorCommand::InsertChar('i')))
    );
  }

  #[test]
  fn normal_command_maps_movement_keys() {
    assert_eq!(
      normal_command(KeyCode::Char('h')),
      Some(Command::Editor(EditorCommand::MoveLeft))
    );
    assert_eq!(
      normal_command(KeyCode::Char('j')),
      Some(Command::Editor(EditorCommand::MoveDown))
    );
    assert_eq!(
      normal_command(KeyCode::Char('k')),
      Some(Command::Editor(EditorCommand::MoveUp))
    );
    assert_eq!(
      normal_command(KeyCode::Char('l')),
      Some(Command::Editor(EditorCommand::MoveRight))
    );
  }

  #[test]
  fn normal_command_maps_i_to_enter_insert_mode() {
    assert_eq!(
      normal_command(KeyCode::Char('i')),
      Some(Command::Editor(EditorCommand::EnterInsertMode))
    );
  }

  #[test]
  fn normal_command_maps_q_to_quit() {
    assert_eq!(normal_command(KeyCode::Char('q')), Some(Command::Quit));
  }

  #[test]
  fn normal_command_ignores_escape() {
    assert_eq!(normal_command(KeyCode::Esc), None);
  }

  #[test]
  fn normal_command_ignores_unbound_keys() {
    assert_eq!(normal_command(KeyCode::Char('b')), None);
  }

  #[test]
  fn insert_command_maps_escape_to_enter_normal_mode() {
    assert_eq!(
      insert_command(KeyCode::Esc),
      Some(Command::Editor(EditorCommand::EnterNormalMode))
    );
  }

  #[test]
  fn insert_command_maps_characters_to_insert_char() {
    for c in ['a', 'A', '1', ' ', '鑽'] {
      assert_eq!(
        insert_command(KeyCode::Char(c)),
        Some(Command::Editor(EditorCommand::InsertChar(c)))
      );
    }
  }

  #[test]
  fn insert_command_treats_normal_mode_keys_as_text() {
    for c in ['h', 'j', 'k', 'l', 'i', 'q'] {
      assert_eq!(
        insert_command(KeyCode::Char(c)),
        Some(Command::Editor(EditorCommand::InsertChar(c)))
      );
    }
  }

  #[test]
  fn insert_command_ignores_unsupported_keys() {
    assert_eq!(insert_command(KeyCode::Enter), None);
    assert_eq!(insert_command(KeyCode::Backspace), None);
    assert_eq!(insert_command(KeyCode::Left), None);
  }
}
