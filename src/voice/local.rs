//! Local Whisper implementation using whisper-rs

#![allow(dead_code)]

use anyhow::Result;

use crate::config::schema::WhisperConfig;

/// Local Whisper using whisper-rs (whisper.cpp bindings)
pub struct LocalWhisper {
    /// Whether the model is loaded
    ready: bool,
    
    /// Model path (will be loaded from config)
    model_path: String,
}

impl LocalWhisper {
    /// Create a new local whisper instance
    pub fn new(config: &WhisperConfig) -> Result<Self> {
        Ok(Self {
            ready: false,
            model_path: format!("whisper-{}", config.model),
        })
    }
    
    /// Transcribe audio data
    pub fn transcribe(&self, _audio_data: &[f32]) -> Result<String> {
        if !self.ready {
            anyhow::bail!("Whisper model not loaded");
        }
        
        // This will be implemented with actual whisper-rs
        // For now, return placeholder
        Ok("transcribed text".to_string())
    }
    
    /// Check if ready
    pub fn is_ready(&self) -> bool {
        self.ready
    }
}
