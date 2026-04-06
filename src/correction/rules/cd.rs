//! CD correction rule - spellchecks directory names
//!
//! Example: "cd Documetns" → "cd Documents"

use crate::correction::engine::Command;
use crate::correction::rules::Rule;
use std::fs;

/// Rule for correcting cd command directory names
pub struct CdCorrectionRule {
    priority: u32,
}

impl CdCorrectionRule {
    pub fn new() -> Self {
        Self { priority: 600 }
    }
}

impl Rule for CdCorrectionRule {
    fn name(&self) -> &str {
        "cd_correction"
    }
    
    fn priority(&self) -> u32 {
        self.priority
    }
    
    fn matches(&self, command: &Command) -> bool {
        // Only applies to cd commands
        if command.script_parts.first().map(|s| s != "cd").unwrap_or(true) {
            return false;
        }
        
        // Check if output shows directory not found
        let output_lower = command.output.to_lowercase();
        
        output_lower.contains("no such file or directory")
            || output_lower.contains("directory not found")
            || output_lower.contains("not a directory")
            || command.exit_code == Some(1)
    }
    
    fn get_correction(&self, command: &Command) -> Option<String> {
        if command.script_parts.len() < 2 {
            return None;
        }
        
        let target_dir = &command.script_parts[1];
        
        // Try to find a similar directory
        if let Some(suggestion) = find_similar_directory(target_dir) {
            return Some(format!("cd {}", suggestion));
        }
        
        None
    }
}

/// Find a directory with a similar name in the current directory
fn find_similar_directory(target: &str) -> Option<String> {
    let current_dir = std::env::current_dir().ok()?;
    
    // Read all entries in current directory
    let entries = fs::read_dir(&current_dir).ok()?;
    
    let mut best_match: Option<(String, usize)> = None;
    let target_lower = target.to_lowercase();
    let max_distance = calculate_max_distance(target_lower.len());
    
    for entry in entries.flatten() {
        if let Ok(metadata) = entry.metadata() {
            if metadata.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                let name_lower = name.to_lowercase();
                
                // Calculate Levenshtein distance
                let distance = levenshtein::levenshtein(&target_lower, &name_lower);
                
                if distance <= max_distance {
                    if let Some((_, best_dist)) = &best_match {
                        if distance < *best_dist {
                            best_match = Some((name, distance));
                        }
                    } else {
                        best_match = Some((name, distance));
                    }
                }
            }
        }
    }
    
    best_match.map(|(name, _)| name)
}

/// Calculate maximum acceptable distance based on length
fn calculate_max_distance(len: usize) -> usize {
    match len {
        0..=3 => 1,
        4..=7 => 2,
        8..=12 => 3,
        _ => 4,
    }
}
