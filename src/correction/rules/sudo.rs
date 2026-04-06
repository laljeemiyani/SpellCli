//! Sudo rule - prepends sudo when permission denied
//!
//! Example: "apt update" → "sudo apt update" (when output contains "permission denied")

use crate::correction::engine::Command;
use crate::correction::rules::Rule;

/// Rule that adds sudo when permission is denied
pub struct SudoRule {
    priority: u32,
}

impl SudoRule {
    pub fn new() -> Self {
        Self { priority: 100 }
    }
}

impl Rule for SudoRule {
    fn name(&self) -> &str {
        "sudo"
    }
    
    fn priority(&self) -> u32 {
        self.priority
    }
    
    fn matches(&self, command: &Command) -> bool {
        // Check if output contains permission errors
        let output_lower = command.output.to_lowercase();
        
        output_lower.contains("permission denied")
            || output_lower.contains("not permitted")
            || output_lower.contains("operation not permitted")
            || output_lower.contains("access denied")
            || output_lower.contains("requires root")
            || output_lower.contains("need to be root")
    }
    
    fn get_correction(&self, command: &Command) -> Option<String> {
        // Don't add sudo if already present
        if command.script_parts.first().map(|s| s == "sudo").unwrap_or(false) {
            return None;
        }
        
        Some(format!("sudo {}", command.script))
    }
}
