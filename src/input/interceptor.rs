//! Input interceptor - captures and modifies keystrokes
//!
//! This sits between the user's keyboard and the PTY,
//! allowing us to spell-check and correct input in real-time

#![allow(dead_code)]

use tracing::debug;

/// Intercepts and manages user input before it reaches the PTY
pub struct InputInterceptor {
    /// Current input buffer
    buffer: String,
    
    /// Cursor position in the buffer
    cursor_pos: usize,
    
    /// Whether we're currently intercepting
    active: bool,
}

impl InputInterceptor {
    /// Create a new input interceptor
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            cursor_pos: 0,
            active: true,
        }
    }
    
    /// Capture a keystroke
    pub fn capture(&mut self, key: &str) {
        if !self.active {
            return;
        }
        
        match key {
            "Backspace" => self.handle_backspace(),
            "Delete" => self.handle_delete(),
            "Left" => self.handle_left(),
            "Right" => self.handle_right(),
            "Enter" => self.handle_enter(),
            "Tab" => self.handle_tab(),
            "Escape" => self.handle_escape(),
            char if char.chars().count() == 1 => self.handle_char(char),
            _ => debug!("Unhandled key: {}", key),
        }
    }
    
    /// Get the current input buffer
    pub fn get_buffer(&self) -> &str {
        &self.buffer
    }
    
    /// Apply a correction to the buffer
    pub fn apply_correction(&mut self, correction: Correction) {
        let start = correction.position.0;
        let end = correction.position.1;
        
        self.buffer.replace_range(start..end, &correction.replacement);
        
        // Adjust cursor position
        let old_len = end - start;
        let new_len = correction.replacement.len();
        self.cursor_pos = self.cursor_pos.saturating_sub(old_len) + new_len;
        
        debug!(
            "Applied correction: '{}' -> '{}' at {}..{}",
            correction.original, correction.replacement, start, end
        );
    }
    
    /// Clear the input buffer (after Enter is pressed)
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.cursor_pos = 0;
    }
    
    // Private handler methods
    
    fn handle_backspace(&mut self) {
        if self.cursor_pos > 0 {
            self.buffer.remove(self.cursor_pos - 1);
            self.cursor_pos -= 1;
        }
    }
    
    fn handle_delete(&mut self) {
        if self.cursor_pos < self.buffer.len() {
            self.buffer.remove(self.cursor_pos);
        }
    }
    
    fn handle_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }
    
    fn handle_right(&mut self) {
        if self.cursor_pos < self.buffer.len() {
            self.cursor_pos += 1;
        }
    }
    
    fn handle_enter(&mut self) {
        // Buffer will be sent to PTY, then cleared
        debug!("Enter pressed, buffer: {}", self.buffer);
    }
    
    fn handle_tab(&mut self) {
        // Tab will accept current spell check suggestion
        debug!("Tab pressed - will accept suggestion");
    }
    
    fn handle_escape(&mut self) {
        // Escape will reject current spell check suggestion
        debug!("Escape pressed - ignoring suggestion");
    }
    
    fn handle_char(&mut self, ch: &str) {
        self.buffer.insert_str(self.cursor_pos, ch);
        self.cursor_pos += ch.len();
    }
}

/// A correction suggestion
pub struct Correction {
    /// The original text
    pub original: String,
    
    /// The suggested replacement
    pub replacement: String,
    
    /// Position in the buffer (start, end)
    pub position: (usize, usize),
    
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
}
