//! Dictionary management for spell checking

#![allow(dead_code)]

use anyhow::Result;
use std::collections::HashSet;
use tracing::info;

use crate::config::schema::SpellcheckConfig;

/// Dictionary manager with multiple dictionary sources
pub struct Dictionary {
    /// Main dictionary words (from Hunspell or similar)
    main_words: HashSet<String>,
    
    /// Custom user-defined words
    custom_words: HashSet<String>,
    
    /// Technical terms dictionary
    tech_terms: HashSet<String>,
}

impl Dictionary {
    /// Create a new dictionary manager
    pub fn new(config: &SpellcheckConfig) -> Result<Self> {
        let mut dict = Self {
            main_words: HashSet::new(),
            custom_words: HashSet::new(),
            tech_terms: HashSet::new(),
        };
        
        // Load dictionaries based on config
        dict.load_main_dictionary(&config.language)?;
        dict.load_tech_terms()?;
        dict.load_custom_dictionaries(&config.dictionaries)?;
        
        info!(
            "Dictionary loaded: {} main, {} tech, {} custom words",
            dict.main_words.len(),
            dict.tech_terms.len(),
            dict.custom_words.len()
        );
        
        Ok(dict)
    }
    
    /// Check if a word is in any dictionary
    pub fn contains(&self, word: &str) -> bool {
        let word_lower = word.to_lowercase();
        
        self.main_words.contains(&word_lower)
            || self.custom_words.contains(&word_lower)
            || self.tech_terms.contains(&word_lower)
    }
    
    /// Add a word to the custom dictionary
    pub fn add_custom_word(&mut self, word: &str) -> Result<()> {
        self.custom_words.insert(word.to_lowercase());
        Ok(())
    }
    
    /// Remove a word from the custom dictionary
    pub fn remove_custom_word(&mut self, word: &str) -> Result<()> {
        self.custom_words.remove(&word.to_lowercase());
        Ok(())
    }
    
    /// Get all custom words
    pub fn get_custom_words(&self) -> Vec<&String> {
        self.custom_words.iter().collect()
    }
    
    // Private methods
    
    fn load_main_dictionary(&mut self, language: &str) -> Result<()> {
        // Load Hunspell dictionary for the specified language
        // This will be implemented with actual file loading
        info!("Loading main dictionary for language: {}", language);
        
        // Placeholder - will load from dictionaries/en-US.dic
        // For now, add some common English words
        let common_words = vec![
            "the", "be", "to", "of", "and", "a", "in", "that", "have", "i",
            "it", "for", "not", "on", "with", "he", "as", "you", "do", "at",
            "this", "but", "his", "by", "from", "they", "we", "say", "her", "she",
            "or", "an", "will", "my", "one", "all", "would", "there", "their", "what",
        ];
        
        for word in common_words {
            self.main_words.insert(word.to_string());
        }
        
        Ok(())
    }
    
    fn load_tech_terms(&mut self) -> Result<()> {
        // Common technical terms
        let tech_terms = vec![
            "npm", "git", "docker", "kubectl", "cargo", "rust", "node",
            "express", "react", "vue", "angular", "typescript", "javascript",
            "python", "pip", "conda", "yarn", "webpack", "vite",
            "api", "url", "http", "https", "ssh", "ftp", "cli",
            "sudo", "chmod", "chown", "grep", "awk", "sed",
            "qwen", "claude", "gemini", "copilot",
            "install", "uninstall", "build", "run", "test", "deploy",
            "commit", "push", "pull", "merge", "branch", "checkout",
            "config", "init", "start", "stop", "restart", "status",
        ];
        
        for term in tech_terms {
            self.tech_terms.insert(term.to_string());
        }
        
        Ok(())
    }
    
    fn load_custom_dictionaries(&mut self, dict_paths: &[String]) -> Result<()> {
        // Load custom dictionaries from files
        for path in dict_paths {
            info!("Loading custom dictionary: {}", path);
            // Will be implemented with actual file loading
        }
        
        Ok(())
    }
}
