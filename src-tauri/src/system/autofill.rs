use anyhow::Result;
use enigo::{Enigo, Key, Keyboard, Settings};
use std::thread;
use std::time::Duration;

pub fn auto_fill(username: Option<&str>, password: &str) -> Result<()> {
    thread::sleep(Duration::from_millis(500));

    let mut enigo = Enigo::new(&Settings::default())?;

    if let Some(user) = username {
        enigo.text(user)?;
        thread::sleep(Duration::from_millis(50));
        enigo.key(Key::Tab, enigo::Direction::Click)?;
        thread::sleep(Duration::from_millis(100));
    }

    enigo.text(password)?;
    thread::sleep(Duration::from_millis(100));
    enigo.key(Key::Return, enigo::Direction::Click)?;

    Ok(())
}
