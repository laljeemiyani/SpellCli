//! Suggestion generator - finds corrections for misspelled words

use std::collections::HashMap;
use levenshtein::levenshtein;

use crate::spellcheck::dictionary::Dictionary;

/// Suggestion finder
pub struct Suggester {
    /// Cache for common corrections
    correction_cache: HashMap<String, Vec<String>>,
}

impl Suggester {
    /// Create a new suggester
    pub fn new() -> Self {
        Self {
            correction_cache: HashMap::new(),
        }
    }
    
    /// Find the best correction for a misspelled word
    pub fn find_correction(
        &self,
        word: &str,
        _dictionary: &Dictionary,
        min_confidence: f32,
    ) -> Option<String> {
        // Check cache first
        if let Some(cached) = self.correction_cache.get(word) {
            if !cached.is_empty() {
                return Some(cached[0].clone());
            }
        }
        
        // Common typo corrections
        let common_corrections = get_common_corrections();
        if let Some(correction) = common_corrections.get(word) {
            return Some(correction.clone());
        }
        
        // Find closest word in dictionary using Levenshtein distance
        let mut best_match: Option<(String, usize)> = None;
        let word_lower = word.to_lowercase();
        let max_distance = calculate_max_distance(word.len());
        
        // This is a simplified version - in production, we'd use a more efficient algorithm
        // like SymSpell or a BK-tree for large dictionaries
        let sample_dictionary = get_sample_dictionary();
        
        for dict_word in sample_dictionary {
            let distance = levenshtein(&word_lower, dict_word);
            
            if distance <= max_distance {
                if let Some((_, best_distance)) = &best_match {
                    if distance < *best_distance {
                        best_match = Some((dict_word.to_string(), distance));
                    }
                } else {
                    best_match = Some((dict_word.to_string(), distance));
                }
            }
        }
        
        if let Some((correction, distance)) = best_match {
            let confidence = calculate_confidence_score(distance, word.len());
            
            if confidence >= min_confidence {
                return Some(correction);
            }
        }
        
        None
    }
    
    /// Get all possible suggestions for a word
    pub fn get_all_suggestions(&self, word: &str, _dictionary: &Dictionary) -> Vec<String> {
        let mut suggestions = Vec::new();
        let word_lower = word.to_lowercase();
        let max_distance = calculate_max_distance(word.len());
        
        let sample_dictionary = get_sample_dictionary();
        
        for dict_word in sample_dictionary {
            let distance = levenshtein(&word_lower, dict_word);
            
            if distance <= max_distance {
                suggestions.push(dict_word.to_string());
            }
        }
        
        // Sort by distance (closest first)
        suggestions.sort_by(|a, b| {
            let dist_a = levenshtein(&word_lower, a);
            let dist_b = levenshtein(&word_lower, b);
            dist_a.cmp(&dist_b)
        });
        
        suggestions.dedup();
        suggestions.truncate(5); // Limit to 5 suggestions
        
        suggestions
    }
    
    /// Calculate confidence score for a suggestion
    pub fn calculate_confidence(&self, word: &str, dictionary: &Dictionary) -> f32 {
        if let Some(correction) = self.find_correction(word, dictionary, 0.0) {
            let distance = levenshtein(&word.to_lowercase(), &correction);
            calculate_confidence_score(distance, word.len())
        } else {
            0.0
        }
    }
}

/// Calculate maximum acceptable Levenshtein distance based on word length
fn calculate_max_distance(word_len: usize) -> usize {
    match word_len {
        0..=3 => 1,
        4..=7 => 2,
        8..=12 => 3,
        _ => 4,
    }
}

/// Calculate confidence score from distance and word length
fn calculate_confidence_score(distance: usize, word_len: usize) -> f32 {
    if word_len == 0 {
        return 0.0;
    }
    
    let similarity = 1.0 - (distance as f32 / word_len as f32);
    similarity.max(0.0).min(1.0)
}

/// Common typo corrections (hardcoded for performance)
fn get_common_corrections() -> HashMap<String, String> {
    let mut corrections = HashMap::new();
    
    // Command typos
    corrections.insert("isntall".to_string(), "install".to_string());
    corrections.insert("unistall".to_string(), "uninstall".to_string());
    corrections.insert("intall".to_string(), "install".to_string());
    corrections.insert("istall".to_string(), "install".to_string());
    
    corrections.insert("cmmit".to_string(), "commit".to_string());
    corrections.insert("comit".to_string(), "commit".to_string());
    corrections.insert("commmit".to_string(), "commit".to_string());
    
    corrections.insert("brnch".to_string(), "branch".to_string());
    corrections.insert("branck".to_string(), "branch".to_string());
    
    corrections.insert("pthon".to_string(), "python".to_string());
    corrections.insert("pyton".to_string(), "python".to_string());
    corrections.insert("pthyon".to_string(), "python".to_string());
    
    corrections.insert("nod".to_string(), "node".to_string());
    corrections.insert("nodje".to_string(), "node".to_string());
    
    corrections.insert("sve".to_string(), "save".to_string());
    corrections.insert("sav".to_string(), "save".to_string());
    
    corrections.insert("cretae".to_string(), "create".to_string());
    corrections.insert("crete".to_string(), "create".to_string());
    corrections.insert("ceate".to_string(), "create".to_string());
    
    corrections.insert("compnent".to_string(), "component".to_string());
    corrections.insert("componet".to_string(), "component".to_string());
    
    corrections.insert("useEfect".to_string(), "useEffect".to_string());
    corrections.insert("useMemo".to_string(), "useMemo".to_string());
    
    // Common English typos
    corrections.insert("teh".to_string(), "the".to_string());
    corrections.insert("adn".to_string(), "and".to_string());
    corrections.insert("taht".to_string(), "that".to_string());
    corrections.insert("wiht".to_string(), "with".to_string());
    corrections.insert("fo".to_string(), "of".to_string());
    
    corrections
}

/// Sample dictionary words for demonstration
fn get_sample_dictionary() -> Vec<&'static str> {
    vec![
        "install", "uninstall", "build", "run", "test", "deploy",
        "commit", "push", "pull", "merge", "branch", "checkout",
        "python", "node", "npm", "git", "docker", "cargo",
        "create", "delete", "update", "remove", "list", "show",
        "config", "init", "start", "stop", "restart", "status",
        "express", "react", "vue", "angular", "typescript", "javascript",
        "component", "function", "variable", "constant", "import", "export",
        "useEffect", "useState", "useMemo", "useCallback",
        "the", "and", "that", "with", "for", "not", "this", "what",
        "save", "load", "open", "close", "new", "old",
        "file", "directory", "folder", "path", "command",
    ]
}
