//! Configuration schema

use serde::{Deserialize, Serialize};

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Spell check settings
    pub spellcheck: SpellcheckConfig,
    
    /// Voice input settings
    pub voice: VoiceConfig,
    
    /// Command correction settings
    pub correction: CorrectionConfig,
    
    /// UI settings
    pub ui: UIConfig,
    
    /// Logging settings
    pub logging: LoggingConfig,
}

/// Spell check configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellcheckConfig {
    /// Whether spell check is enabled
    pub enabled: bool,
    
    /// Language (e.g., "en-US", "en-UK")
    pub language: String,
    
    /// Mode: suggestion or autocorrect
    pub mode: String,
    
    /// Dictionary paths or names
    pub dictionaries: Vec<String>,
    
    /// Patterns to ignore
    pub ignore_patterns: Vec<String>,
    
    /// Minimum confidence threshold (0.0 to 1.0)
    pub confidence_threshold: f32,
    
    /// Maximum suggestions to show
    pub max_suggestions: usize,
}

/// Voice input configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceConfig {
    /// Whether voice input is enabled
    pub enabled: bool,
    
    /// Provider: "local" or "openai"
    pub provider: String,
    
    /// Local Whisper settings
    pub whisper: WhisperConfig,
    
    /// OpenAI Whisper settings
    pub openai: OpenAIConfig,
}

/// Local Whisper configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhisperConfig {
    /// Model size: tiny, base, small, medium
    pub model: String,
    
    /// Language code
    pub language: String,
}

/// OpenAI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIConfig {
    /// API key
    pub api_key: String,
    
    /// Model name
    pub model: String,
}

/// Command correction configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionConfig {
    /// Whether correction is enabled
    pub enabled: bool,
    
    /// Require user confirmation
    pub require_confirmation: bool,
    
    /// Rules to include (all or specific names)
    pub rules: RulesConfig,
    
    /// Rule priorities
    pub priority: std::collections::HashMap<String, u32>,
}

/// Rules configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RulesConfig {
    /// Include all rules or specific ones
    pub include: String,
    
    /// Exclude specific rules
    pub exclude: Vec<String>,
}

/// UI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIConfig {
    /// Theme: dark, light, auto
    pub theme: String,
    
    /// Font size
    pub font_size: u32,
    
    /// Font family
    pub font_family: String,
    
    /// Underline color (hex)
    pub underline_color: String,
    
    /// Suggestion popup settings
    pub suggestion_popup: PopupConfig,
}

/// Popup configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopupConfig {
    /// Position: below or above
    pub position: String,
    
    /// Auto-show on error
    pub auto_show: bool,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level: debug, info, warn, error
    pub level: String,
    
    /// Log file path
    pub file: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            spellcheck: SpellcheckConfig {
                enabled: true,
                language: "en-US".to_string(),
                mode: "suggestion".to_string(),
                dictionaries: vec!["tech-terms".to_string()],
                ignore_patterns: vec!["urls".to_string(), "filePaths".to_string()],
                confidence_threshold: 0.75,
                max_suggestions: 3,
            },
            voice: VoiceConfig {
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
            },
            correction: CorrectionConfig {
                enabled: true,
                require_confirmation: true,
                rules: RulesConfig {
                    include: "all".to_string(),
                    exclude: vec![],
                },
                priority: std::collections::HashMap::new(),
            },
            ui: UIConfig {
                theme: "dark".to_string(),
                font_size: 14,
                font_family: "JetBrains Mono".to_string(),
                underline_color: "#FF4444".to_string(),
                suggestion_popup: PopupConfig {
                    position: "below".to_string(),
                    auto_show: true,
                },
            },
            logging: LoggingConfig {
                level: "warn".to_string(),
                file: String::new(),
            },
        }
    }
}
