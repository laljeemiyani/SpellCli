//! Spell check overlay - renders underlines and suggestion popups

#![allow(dead_code)]

use eframe::egui;
use crate::spellcheck::engine::Suggestion;

/// Overlay that displays spell check suggestions
pub struct SpellCheckOverlay {
    /// Current suggestions to display
    suggestions: Vec<Suggestion>,
}

impl SpellCheckOverlay {
    /// Create a new overlay
    pub fn new() -> Self {
        Self {
            suggestions: Vec::new(),
        }
    }
    
    /// Update overlay with new suggestions
    pub fn update(&mut self, suggestions: Vec<Suggestion>) {
        self.suggestions = suggestions;
    }
    
    /// Clear all suggestions
    pub fn clear(&mut self) {
        self.suggestions.clear();
    }
    
    /// Get a suggestion by index
    pub fn get_suggestion(&self, index: usize) -> Option<&Suggestion> {
        self.suggestions.get(index)
    }
    
    /// Get all suggestions
    pub fn get_all_suggestions(&self) -> &[Suggestion] {
        &self.suggestions
    }
    
    /// Remove a suggestion by index
    pub fn remove_suggestion(&mut self, index: usize) {
        if index < self.suggestions.len() {
            self.suggestions.remove(index);
        }
    }
    
    /// Render the overlay (kept for compatibility, but actual UI is in app.rs side panel)
    pub fn render(&self, _ctx: &egui::Context) {
        // Suggestions are now shown in the side panel
    }
}
