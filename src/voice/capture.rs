//! Audio capture from microphone using cpal
//!
//! NOTE: This module requires cpal which requires audio drivers
//! Temporarily disabled until dependencies are available

#![allow(dead_code)]

use anyhow::Result;
use tracing::info;

/// Audio capture manager (stub)
pub struct AudioCapture {
    /// Whether capture is active
    active: bool,
}

impl AudioCapture {
    /// Create a new audio capture instance
    pub fn new() -> Result<Self> {
        Ok(Self {
            active: false,
        })
    }
    
    /// Start capturing audio
    pub fn start(&mut self) -> Result<()> {
        info!("Audio capture start (stub - cpal not available)");
        self.active = true;
        Ok(())
    }
    
    /// Stop capturing audio
    pub fn stop(&mut self) {
        self.active = false;
        info!("Audio capture stopped");
    }
    
    /// Get captured audio data
    pub fn get_audio_data(&self) -> Option<Vec<f32>> {
        None  // Stub - no actual audio capture
    }
}
