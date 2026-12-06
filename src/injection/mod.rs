use arboard::Clipboard;
use std::sync::{Mutex, OnceLock};

// On Linux the copied text only lives as long as the Clipboard that set it: dropping it
// clears the selection unless a clipboard manager takes it over (GNOME does, niri/sway don't).
// Keep one Clipboard for the life of the app so the transcript stays pasteable.
static CLIPBOARD: OnceLock<Mutex<Clipboard>> = OnceLock::new();

// Copy text to clipboard
pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    let clipboard = match CLIPBOARD.get() {
        Some(c) => c,
        None => {
            let c = Clipboard::new().map_err(|e| format!("Failed to open clipboard: {e}"))?;
            CLIPBOARD.get_or_init(|| Mutex::new(c))
        }
    };
    clipboard
        .lock()
        .map_err(|_| "Clipboard lock poisoned".to_string())?
        .set_text(text.to_string())
        .map_err(|e| format!("Failed to write to clipboard: {e}"))?;
    println!("[WhisperShell] ✅ Transcript copied to clipboard ({} chars)", text.len());
    Ok(())
}
