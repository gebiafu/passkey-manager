use anyhow::Result;
use std::time::Duration;
use tauri::AppHandle;

pub fn copy_with_clear(app: AppHandle, text: String, timeout_secs: u64) -> Result<()> {
    use arboard::Clipboard;

    let mut clipboard = Clipboard::new()?;
    clipboard.set_text(&text)?;

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(timeout_secs));
        if let Ok(mut cb) = Clipboard::new() {
            let _ = cb.clear();
        }
    });

    Ok(())
}

pub fn clear_clipboard() -> Result<()> {
    use arboard::Clipboard;

    let mut clipboard = Clipboard::new()?;
    clipboard.clear()?;
    Ok(())
}
