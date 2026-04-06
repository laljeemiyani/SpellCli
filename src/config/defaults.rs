//! Default configuration values

#![allow(dead_code)]

use crate::config::schema::*;

/// Get default configuration
pub fn get_defaults() -> Config {
    Config::default()
}

/// Get default spell check settings
pub fn default_spellcheck() -> SpellcheckConfig {
    SpellcheckConfig {
        enabled: true,
        language: "en-US".to_string(),
        mode: "suggestion".to_string(),
        dictionaries: vec!["tech-terms".to_string()],
        ignore_patterns: vec!["urls".to_string(), "filePaths".to_string()],
        confidence_threshold: 0.75,
        max_suggestions: 3,
    }
}

/// Get default voice settings
pub fn default_voice() -> VoiceConfig {
    VoiceConfig {
        enabled: true,
        provider: "local".to_string(),
        whisper: WhisperConfig {
            model: "base".to_string(),
            language: "en".to_string(),
        },
        openai: OpenAIConfig {
            api_key: String::new(),
            model: "whisper-1".to_string(),
        },
    }
}

/// Get default correction settings
pub fn default_correction() -> CorrectionConfig {
    CorrectionConfig {
        enabled: true,
        require_confirmation: true,
        rules: RulesConfig {
            include: "all".to_string(),
            exclude: vec![],
        },
        priority: std::collections::HashMap::new(),
    }
}
