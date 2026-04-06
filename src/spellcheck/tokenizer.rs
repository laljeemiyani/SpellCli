//! Text tokenizer for spell checking
//!
//! Splits text into words/tokens while preserving positions

#![allow(dead_code)]

/// A token from the input text
#[derive(Debug, Clone)]
pub struct Token {
    /// The token text
    pub text: String,
    
    /// Position in the original text (start byte, end byte)
    pub position: (usize, usize),
    
    /// Whether this token looks like a technical term (contains numbers, hyphens, etc.)
    pub is_tech_term: bool,
}

/// Tokenizer for splitting text into checkable units
pub struct Tokenizer {
    // Configuration could go here
}

impl Tokenizer {
    /// Create a new tokenizer
    pub fn new() -> Self {
        Self {}
    }
    
    /// Tokenize text into words
    pub fn tokenize(&self, text: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        let mut current_word = String::new();
        let mut current_start = 0;
        
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        
        for (_i, (idx, ch)) in chars.iter().enumerate() {
            if is_word_char(*ch) {
                if current_word.is_empty() {
                    current_start = *idx;
                }
                current_word.push(*ch);
            } else {
                if !current_word.is_empty() {
                    tokens.push(Token {
                        text: current_word.clone(),
                        position: (current_start, *idx),
                        is_tech_term: looks_like_tech_term(&current_word),
                    });
                    current_word.clear();
                }
            }
        }
        
        // Don't forget the last word
        if !current_word.is_empty() {
            let end_idx = chars.last().map(|(idx, _)| idx + 1).unwrap_or(text.len());
            tokens.push(Token {
                text: current_word.clone(),
                position: (current_start, end_idx),
                is_tech_term: looks_like_tech_term(&current_word),
            });
        }
        
        tokens
    }
}

/// Check if a character is part of a word
fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '-' || ch == '_'
}

/// Heuristic to detect technical terms
fn looks_like_tech_term(word: &str) -> bool {
    // Contains numbers (e.g., "node18", "python3")
    if word.chars().any(|c| c.is_numeric()) {
        return true;
    }
    
    // Contains hyphens (e.g., "react-native", "my-package")
    if word.contains('-') {
        return true;
    }
    
    // All lowercase with no vowels removed (common in tech: "npm", "git")
    if word.len() <= 5 && word.chars().all(|c| c.is_ascii_lowercase()) {
        return true;
    }
    
    false
}
