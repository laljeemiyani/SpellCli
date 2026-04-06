//! Transcriber - manages speech-to-text conversion

#![allow(dead_code)]

use anyhow::Result;

use crate::config::schema::VoiceConfig;
use crate::voice::local::LocalWhisper;
use crate::voice::cloud::CloudWhisper;

/// Voice provider type
pub enum VoiceProvider {
    /// Local Whisper (whisper-rs)
    Local(LocalWhisper),
    
    /// OpenAI Whisper API
    Cloud(CloudWhisper),
}

/// Transcriber manages the voice-to-text pipeline
pub struct Transcriber {
    provider: VoiceProvider,
}

impl Transcriber {
    /// Create a new transcriber
    pub fn new(config: &VoiceConfig) -> Result<Self> {
        let provider = match config.provider.as_str() {
            "local" => {
                VoiceProvider::Local(LocalWhisper::new(&config.whisper)?)
            }
            "openai" | "cloud" => {
                VoiceProvider::Cloud(CloudWhisper::new(&config.openai)?)
            }
            _ => anyhow::bail!("Unknown voice provider: {}", config.provider),
        };
        
        Ok(Self { provider })
    }
    
    /// Transcribe audio data to text
    pub fn transcribe(&self, audio_data: &[f32]) -> Result<String> {
        match &self.provider {
            VoiceProvider::Local(whisper) => whisper.transcribe(audio_data),
            VoiceProvider::Cloud(whisper) => whisper.transcribe(audio_data),
        }
    }
    
    /// Check if the transcriber is ready
    pub fn is_ready(&self) -> bool {
        match &self.provider {
            VoiceProvider::Local(whisper) => whisper.is_ready(),
            VoiceProvider::Cloud(whisper) => whisper.is_ready(),
        }
    }
}
