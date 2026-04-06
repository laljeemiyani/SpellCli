//! Keyboard input handling

use eframe::egui;

/// Process keyboard events for the terminal
pub fn handle_keyboard_event(event: &egui::Event) -> Option<String> {
    match event {
        egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => {
            // Handle special keys
            match key {
                egui::Key::Enter => Some("Enter".to_string()),
                egui::Key::Backspace => Some("Backspace".to_string()),
                egui::Key::Delete => Some("Delete".to_string()),
                egui::Key::ArrowLeft => Some("Left".to_string()),
                egui::Key::ArrowRight => Some("Right".to_string()),
                egui::Key::ArrowUp => Some("Up".to_string()),
                egui::Key::ArrowDown => Some("Down".to_string()),
                egui::Key::Tab => Some("Tab".to_string()),
                egui::Key::Escape => Some("Escape".to_string()),
                _ => {
                    // Handle character input
                    let text = key.name();
                    // Only pass through if no modifiers (or just shift)
                    if modifiers.is_none() || modifiers.shift {
                        Some(text.to_string())
                    } else {
                        // Ctrl/Alt combinations
                        None
                    }
                }
            }
        }
        _ => None,
    }
}
