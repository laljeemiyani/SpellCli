//! Rule registry - manages correction rules
//!
//! Loads and prioritizes all built-in correction rules

#![allow(dead_code)]

use anyhow::Result;
use tracing::info;

use crate::correction::engine::{Command, Correction};

mod sudo;
mod no_command;
mod git;
mod npm;
mod cd;

use sudo::SudoRule;
use no_command::NoCommandRule;
use git::GitRules;
use npm::NpmRules;
use cd::CdCorrectionRule;

/// Rule trait - all correction rules must implement this
pub trait Rule: Send + Sync {
    /// Rule name (unique identifier)
    fn name(&self) -> &str;
    
    /// Rule priority (lower = higher priority, default 1000)
    fn priority(&self) -> u32 {
        1000
    }
    
    /// Whether the rule is enabled by default
    fn enabled_by_default(&self) -> bool {
        true
    }
    
    /// Check if this rule matches the command
    fn matches(&self, command: &Command) -> bool;
    
    /// Get the corrected command
    fn get_correction(&self, command: &Command) -> Option<String>;
    
    /// Optional side effect (e.g., running additional commands)
    fn side_effect(&self, _old_command: &Command, _new_command: &str) {}
}

/// Rule registry that manages all correction rules
pub struct RuleRegistry {
    /// All registered rules (sorted by priority)
    rules: Vec<Box<dyn Rule>>,
}

impl RuleRegistry {
    /// Create a new rule registry with all built-in rules
    pub fn new() -> Result<Self> {
        let mut registry = Self {
            rules: Vec::new(),
        };
        
        // Register all built-in rules
        registry.register_builtin_rules();
        
        info!("Registered {} correction rules", registry.rules.len());
        
        Ok(registry)
    }
    
    /// Register a single rule
    pub fn register(&mut self, rule: Box<dyn Rule>) {
        self.rules.push(rule);
        
        // Sort by priority (lower number = higher priority)
        self.rules.sort_by_key(|r| r.priority());
    }
    
    /// Match a command against all rules
    pub fn match_rule(&self, command: &Command) -> Option<Correction> {
        for rule in &self.rules {
            if rule.matches(command) {
                if let Some(corrected) = rule.get_correction(command) {
                    // Calculate confidence based on rule priority
                    let confidence = calculate_confidence(rule.priority());
                    
                    return Some(Correction {
                        original: command.script.clone(),
                        corrected,
                        rule_name: rule.name().to_string(),
                        confidence,
                    });
                }
            }
        }
        
        None
    }
    
    /// Get the number of registered rules
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
    
    /// List all registered rules
    pub fn list_rules(&self) -> Vec<(&str, u32)> {
        self.rules
            .iter()
            .map(|r| (r.name(), r.priority()))
            .collect()
    }
    
    // Private methods
    
    fn register_builtin_rules(&mut self) {
        // High priority rules (100-500)
        self.register(Box::new(SudoRule::new())); // 100
        
        // Medium priority rules (500-1000)
        self.register(Box::new(NoCommandRule::new())); // 500
        self.register(Box::new(CdCorrectionRule::new())); // 600
        
        // Git rules (700-800)
        let git_rules = GitRules::new();
        for rule in git_rules.into_rules() {
            self.register(rule);
        }
        
        // NPM rules (800-900)
        let npm_rules = NpmRules::new();
        for rule in npm_rules.into_rules() {
            self.register(rule);
        }
    }
}

/// Calculate confidence score from rule priority
fn calculate_confidence(priority: u32) -> f32 {
    // Higher priority (lower number) = higher confidence
    match priority {
        0..=200 => 0.95,  // Very high confidence
        201..=500 => 0.85, // High confidence
        501..=800 => 0.75, // Medium confidence
        _ => 0.65,         // Lower confidence
    }
}
