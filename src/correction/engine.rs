//! Command correction rule engine
//!
//! Thfuck-style automatic command correction using a rule-based system

#![allow(dead_code)]

use anyhow::Result;
use tracing::{debug, info};

use crate::correction::rules::RuleRegistry;

/// Command to be corrected
#[derive(Debug, Clone)]
pub struct Command {
    /// Full command string
    pub script: String,
    
    /// Command output (if executed)
    pub output: String,
    
    /// Exit status
    pub exit_code: Option<i32>,
    
    /// Parsed command parts
    pub script_parts: Vec<String>,
}

impl Command {
    /// Create a new command from a string
    pub fn new(script: &str) -> Self {
        let parts: Vec<String> = script.split_whitespace()
            .map(String::from)
            .collect();
        
        Self {
            script: script.to_string(),
            output: String::new(),
            exit_code: None,
            script_parts: parts,
        }
    }
    
    /// Create a command with output and exit code
    pub fn with_result(script: &str, output: &str, exit_code: i32) -> Self {
        let mut cmd = Self::new(script);
        cmd.output = output.to_string();
        cmd.exit_code = Some(exit_code);
        cmd
    }
    
    /// Check if command contains a substring
    pub fn contains(&self, substring: &str) -> bool {
        self.script.contains(substring)
    }
    
    /// Check if output contains a substring
    pub fn output_contains(&self, substring: &str) -> bool {
        self.output.contains(substring)
    }
}

/// Correction suggestion
#[derive(Debug, Clone)]
pub struct Correction {
    /// Original command
    pub original: String,
    
    /// Corrected command
    pub corrected: String,
    
    /// Rule that generated this correction
    pub rule_name: String,
    
    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
}

/// Correction engine
pub struct CorrectionEngine {
    /// Rule registry
    rules: RuleRegistry,
}

impl CorrectionEngine {
    /// Create a new correction engine
    pub fn new() -> Result<Self> {
        let rules = RuleRegistry::new()?;
        info!("Correction engine initialized with {} rules", rules.rule_count());
        
        Ok(Self { rules })
    }
    
    /// Get correction for a command
    pub fn correct(&self, command: &Command) -> Option<Correction> {
        debug!("Checking command for corrections: {}", command.script);
        
        // Try to match rules (processed by priority)
        self.rules.match_rule(command)
    }
    
    /// Get correction for a failed command (with output)
    pub fn correct_failed_command(
        &self,
        script: &str,
        output: &str,
        exit_code: i32,
    ) -> Option<Correction> {
        let command = Command::with_result(script, output, exit_code);
        self.correct(&command)
    }
}
