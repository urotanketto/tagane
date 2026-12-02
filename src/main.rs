use crossterm::event;
use crossterm::terminal;
use std::env;
use std::fs;
use std::io;

fn read_event() -> io::Result<event::Event> {
  terminal::enable_raw_mode()?;

  let result = event::read();

  terminal::disable_raw_mode()?;

  result
}

fn main() {
  let filename = match env::args().nth(1) {
    Some(path) => path,
    None => {
      eprintln!("Error: No file specified");
      std::process::exit(1);
    }
  };

  let content = match fs::read_to_string(&filename) {
    Ok(text) => text,
    Err(error) => {
      eprintln!("Error: Failed to read '{filename}': {error}");
      std::process::exit(1);
    }
  };

  print!("{content}");

  loop {
    let input = match read_event() {
      Ok(event) => event,
      Err(error) => {
        eprintln!("Error: Failed to read event: {error}");
        std::process::exit(1);
      }
    };

    if let event::Event::Key(key) = input {
      if key.code == event::KeyCode::Char('q') {
        break;
      }
      println!("{key:?}");
    }
  }
}
