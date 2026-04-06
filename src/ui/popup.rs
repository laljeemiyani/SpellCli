//! Suggestion popup window

#![allow(dead_code)]

use eframe::egui;

/// Popup showing spell check suggestions
pub struct SuggestionPopup {
    /// Position to show the popup
    position: egui::Pos2,
    
    /// Suggestions to display
    suggestions: Vec<String>,
    
    /// Whether the popup is visible
    pub visible: bool,
}

impl SuggestionPopup {
    /// Create a new suggestion popup
    pub fn new() -> Self {
        Self {
            position: egui::Pos2::ZERO,
            suggestions: Vec::new(),
            visible: false,
        }
    }
    
    /// Show the popup with suggestions
    pub fn show(&mut self, position: egui::Pos2, suggestions: Vec<String>) {
        self.position = position;
        self.suggestions = suggestions;
        self.visible = true;
    }
    
    /// Hide the popup
    pub fn hide(&mut self) {
        self.visible = false;
    }
    
    /// Render the popup
    pub fn render(&self, ctx: &egui::Context) -> Option<usize> {
        if !self.visible {
            return None;
        }
        
        let mut selected_index = None;
        
        egui::Window::new("Spell Suggestions")
            .fixed_pos(self.position)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label("💡 Did you mean:");
                
                for (i, suggestion) in self.suggestions.iter().enumerate() {
                    if ui.button(suggestion).clicked() {
                        selected_index = Some(i);
                    }
                }
                
                ui.separator();
                ui.label("Press Tab to accept, Esc to ignore");
            });
        
        selected_index
    }
}
