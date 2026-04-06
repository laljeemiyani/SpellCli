//! Theme management for the terminal

#![allow(dead_code)]

use eframe::egui;

/// Available themes
#[derive(Debug, Clone, PartialEq)]
pub enum Theme {
    Dark,
    Light,
    Auto, // Follows system
}

/// Theme manager
pub struct ThemeManager {
    current_theme: Theme,
}

impl ThemeManager {
    /// Create a new theme manager
    pub fn new(theme: Theme) -> Self {
        Self {
            current_theme: theme,
        }
    }
    
    /// Apply theme to egui context
    pub fn apply(&self, ctx: &egui::Context) {
        match self.current_theme {
            Theme::Dark => self.apply_dark_theme(ctx),
            Theme::Light => self.apply_light_theme(ctx),
            Theme::Auto => {
                // Detect system theme (simplified)
                self.apply_dark_theme(ctx)
            }
        }
    }
    
    /// Switch to next theme
    pub fn toggle(&mut self, ctx: &egui::Context) {
        self.current_theme = match self.current_theme {
            Theme::Dark => Theme::Light,
            Theme::Light => Theme::Dark,
            Theme::Auto => Theme::Dark,
        };
        self.apply(ctx);
    }
    
    fn apply_dark_theme(&self, ctx: &egui::Context) {
        let mut style = egui::Style::default();
        style.visuals = egui::Visuals::dark();
        ctx.set_style(style);
    }
    
    fn apply_light_theme(&self, ctx: &egui::Context) {
        let mut style = egui::Style::default();
        style.visuals = egui::Visuals::light();
        ctx.set_style(style);
    }
}
