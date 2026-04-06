//! Terminal renderer using wgpu
//!
//! GPU-accelerated terminal rendering

use eframe::egui;

use crate::terminal::grid::TerminalGrid;

/// Terminal renderer
pub struct TerminalRenderer {
    /// Font size
    font_size: f32,
    
    /// Font family
    font_family: String,
    
    /// Background color
    bg_color: egui::Color32,
    
    /// Foreground color
    fg_color: egui::Color32,
}

impl TerminalRenderer {
    /// Create a new renderer
    pub fn new() -> Self {
        Self {
            font_size: 14.0,
            font_family: "JetBrains Mono".to_string(),
            bg_color: egui::Color32::from_rgb(30, 30, 46), // Dark theme background
            fg_color: egui::Color32::from_rgb(205, 214, 244), // Light text
        }
    }
    
    /// Render the terminal grid
    pub fn render(&self, ui: &mut egui::Ui, grid: &TerminalGrid) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.monospace("");
            
            // Render each row
            for row in &grid.rows {
                ui.monospace(row);
            }
        });
    }
    
    /// Set theme colors
    pub fn set_theme(&mut self, bg: egui::Color32, fg: egui::Color32) {
        self.bg_color = bg;
        self.fg_color = fg;
    }
}
