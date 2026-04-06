//! Floating voice input button (🎤)
//!
//! Wispr Flow-style UX: click to speak, text appears at cursor

#![allow(dead_code)]

use eframe::egui;
use tracing::info;

use crate::config::schema::VoiceConfig;
use crate::voice::transcriber::Transcriber;

/// State of the voice input button
#[derive(Debug, Clone, PartialEq)]
pub enum VoiceState {
    /// Not recording, ready to start
    Idle,
    
    /// Currently recording/listening
    Recording,
    
    /// Processing transcription
    Processing,
    
    /// Error occurred
    Error(String),
}

/// Floating voice input button
pub struct VoiceButton {
    /// Current state
    state: VoiceState,
    
    /// Voice transcriber
    transcriber: Option<Transcriber>,
    
    /// Configuration
    config: VoiceConfig,
    
    /// Last transcribed text
    last_transcription: Option<String>,
}

impl VoiceButton {
    /// Create a new voice button
    pub fn new(config: &VoiceConfig) -> anyhow::Result<Self> {
        info!("Initializing voice button with provider: {:?}", config.provider);
        
        let transcriber = Some(Transcriber::new(config)?);
        
        Ok(Self {
            state: VoiceState::Idle,
            transcriber,
            config: config.clone(),
            last_transcription: None,
        })
    }
    
    /// Render the voice button UI
    pub fn render(&mut self, ctx: &egui::Context) {
        // Position in bottom-right corner
        let screen_size = ctx.input(|i| i.screen_rect().size());
        let button_size = egui::Vec2::new(50.0, 50.0);
        let position = egui::Pos2::new(
            screen_size.x - button_size.x - 20.0,
            screen_size.y - button_size.y - 20.0,
        );
        
        egui::Window::new("Voice Input")
            .fixed_pos(position)
            .fixed_size(button_size)
            .resizable(false)
            .title_bar(false)
            .frame(egui::Frame::none()
                .fill(egui::Color32::TRANSPARENT)
                .rounding(egui::Rounding::same(25.0)))
            .show(ctx, |ui| {
                self.render_button(ui);
            });
        
        // Show "Listening..." text when recording
        if self.state == VoiceState::Recording {
            egui::Window::new("Listening Indicator")
                .fixed_pos(egui::Pos2::new(
                    position.x - 80.0,
                    position.y + 10.0,
                ))
                .resizable(false)
                .title_bar(false)
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    ui.label("🎤 Listening...");
                });
        }
    }
    
    /// Render the actual button
    fn render_button(&mut self, ui: &mut egui::Ui) {
        let button_text = match &self.state {
            VoiceState::Idle => "🎤",
            VoiceState::Recording => "🔴",
            VoiceState::Processing => "⏳",
            VoiceState::Error(_) => "❌",
        };
        
        let button = egui::Button::new(button_text)
            .fill(egui::Color32::TRANSPARENT)
            .frame(false);
        
        if ui.add(button).clicked() {
            self.on_click();
        }
    }
    
    /// Handle button click
    fn on_click(&mut self) {
        match &self.state {
            VoiceState::Idle => self.start_recording(),
            VoiceState::Recording => self.stop_recording(),
            VoiceState::Processing => {
                // Do nothing while processing
            }
            VoiceState::Error(_) => {
                // Reset to idle
                self.state = VoiceState::Idle;
            }
        }
    }
    
    /// Start recording
    fn start_recording(&mut self) {
        info!("Voice recording started");
        self.state = VoiceState::Recording;
        
        if let Some(_transcriber) = &mut self.transcriber {
            // Start async transcription
            // This will be implemented with actual audio capture
        }
    }
    
    /// Stop recording
    fn stop_recording(&mut self) {
        info!("Voice recording stopped");
        self.state = VoiceState::Processing;
        
        // Process the recorded audio
        // This will be implemented with actual transcription
    }
    
    /// Get the last transcribed text
    pub fn get_transcription(&self) -> Option<&str> {
        self.last_transcription.as_deref()
    }
    
    /// Clear the last transcription
    pub fn clear_transcription(&mut self) {
        self.last_transcription = None;
    }
}
