//! Ignore patterns for spell checking
//!
//! Automatically skip validation for URLs, file paths, flags, etc.

use regex::Regex;

/// Patterns that should be ignored during spell checking
pub struct IgnorePatterns {
    /// Compiled regex patterns
    patterns: Vec<Regex>,
}

impl IgnorePatterns {
    /// Create a new ignore patterns instance
    pub fn new() -> Self {
        let patterns = vec![
            // URLs
            Regex::new(r"https?://\S+").unwrap(),
            // File paths (Unix-style)
            Regex::new(r"/[^\s]+").unwrap(),
            // File paths (Windows-style)
            Regex::new(r"[A-Z]:\\[^\s]+").unwrap(),
            // Relative paths
            Regex::new(r"\./[^\s]+").unwrap(),
            // Flags (--flag, -f, --long-option=value)
            Regex::new(r"--?\w+(-\w+)*(=\S+)?").unwrap(),
            // Environment variables ($HOME, ${PATH}, %USERPROFILE%)
            Regex::new(r"\$\{?\w+\}?").unwrap(),
            Regex::new(r"%\w+%").unwrap(),
            // Package names (@scope/package)
            Regex::new(r"@\S+/\S+").unwrap(),
            // Code blocks (backtick-wrapped)
            Regex::new(r"`[^`]+`").unwrap(),
            // Email addresses
            Regex::new(r"\S+@\S+\.\S+").unwrap(),
            // Git SHAs and hashes (7+ hex chars)
            Regex::new(r"\b[0-9a-f]{7,}\b").unwrap(),
            // UUIDs
            Regex::new(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b").unwrap(),
        ];
        
        Self { patterns }
    }
    
    /// Check if text should be ignored
    pub fn should_ignore(&self, text: &str) -> bool {
        self.patterns.iter().any(|pattern| pattern.is_match(text))
    }
}
