//! Core spell checking engine
//!
//! Validates text against dictionaries and provides suggestions

#![allow(dead_code)]

use anyhow::Result;
use tracing::debug;

use crate::config::schema::SpellcheckConfig;
use crate::spellcheck::dictionary::Dictionary;
use crate::spellcheck::tokenizer::Tokenizer;
use crate::spellcheck::suggester::Suggester;
use crate::spellcheck::patterns::IgnorePatterns;

/// A spell check suggestion
#[derive(Debug, Clone)]
pub struct Suggestion {
    /// The original misspelled word
    pub original: String,
    
    /// The suggested correction
    pub correction: String,
    
    /// Position in the text (start byte, end byte)
    pub position: (usize, usize),
    
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
}

/// Spell checker engine
pub struct SpellChecker {
    /// Dictionary manager
    dictionary: Dictionary,
    
    /// Text tokenizer
    tokenizer: Tokenizer,
    
    /// Suggestion generator
    suggester: Suggester,
    
    /// Patterns to ignore (URLs, paths, etc.)
    ignore_patterns: IgnorePatterns,
    
    /// Configuration
    config: SpellcheckConfig,
}

impl SpellChecker {
    /// Create a new spell checker
    pub fn new(config: &SpellcheckConfig) -> Result<Self> {
        debug!("Initializing spell checker with config: {:?}", config);
        
        let dictionary = Dictionary::new(config)?;
        let tokenizer = Tokenizer::new();
        let suggester = Suggester::new();
        let ignore_patterns = IgnorePatterns::new();
        
        Ok(Self {
            dictionary,
            tokenizer,
            suggester,
            ignore_patterns,
            config: config.clone(),
        })
    }
    
    /// Check text for spelling errors
    pub fn check(&self, text: &str) -> Vec<Suggestion> {
        let mut suggestions = Vec::new();
        
        // Tokenize the text
        let tokens = self.tokenizer.tokenize(text);
        
        for token in tokens {
            // Skip if token matches ignore pattern
            if self.ignore_patterns.should_ignore(&token.text) {
                continue;
            }
            
            // Check if token is in dictionary
            if !self.dictionary.contains(&token.text) {
                // Find suggestions
                if let Some(suggestion) = self.suggester.find_correction(
                    &token.text,
                    &self.dictionary,
                    self.config.confidence_threshold,
                ) {
                    suggestions.push(Suggestion {
                        original: token.text.clone(),
                        correction: suggestion,
                        position: token.position,
                        confidence: self.suggester.calculate_confidence(
                            &token.text,
                            &self.dictionary,
                        ),
                    });
                }
            }
        }
        
        debug!("Found {} suggestions for text", suggestions.len());
        suggestions
    }
    
    /// Check if a word is spelled correctly
    pub fn is_correct(&self, word: &str) -> bool {
        self.dictionary.contains(word)
    }
    
    /// Get suggestions for a misspelled word
    pub fn suggest(&self, word: &str) -> Vec<String> {
        self.suggester
            .get_all_suggestions(word, &self.dictionary)
    }
    
    /// Add a word to the custom dictionary
    pub fn add_to_dictionary(&mut self, word: &str) -> Result<()> {
        self.dictionary.add_custom_word(word)
    }
}
