//! No command rule - suggests correct command when typo detected
//!
//! Example: "pthon" → "python", "ndoe" → "node"

use crate::correction::engine::Command;
use crate::correction::rules::Rule;
use crate::utils::fuzzy;
use std::collections::HashMap;
use once_cell::sync::Lazy;

/// Common command typos and their corrections
static COMMAND_TYPOS: Lazy<HashMap<&str, &str>> = Lazy::new(|| {
    let mut map = HashMap::new();

    // Python
    map.insert("pthon", "python");
    map.insert("pyton", "python");
    map.insert("pthyon", "python");
    map.insert("pythn", "python");

    // Node
    map.insert("nod", "node");
    map.insert("nodje", "node");
    map.insert("ndoe", "node");

    // Git
    map.insert("gti", "git");
    map.insert("gi", "git");

    // Docker
    map.insert("odcker", "docker");
    map.insert("dockr", "docker");

    // Cargo
    map.insert("crago", "cargo");

    // General
    map.insert("sl", "ls");
    map.insert("l", "ls");
    map.insert("c", "cd");
    map.insert("grpe", "grep");
    map.insert("gerp", "grep");

    map
});

/// Known valid commands for fuzzy fallback
const KNOWN_COMMANDS: &[&str] = &[
    "python", "python3", "node", "npm", "git", "docker", "cargo",
    "ls", "cd", "grep", "cat", "echo", "mkdir", "rm", "cp", "mv",
    "pip", "pip3", "yarn", "curl", "wget", "chmod", "sudo",
];

/// Minimum fuzzy score for a match to be considered valid
const MIN_FUZZY_SCORE: i64 = 60;

/// Rule that corrects common command typos
pub struct NoCommandRule {
    priority: u32,
}

impl NoCommandRule {
    pub fn new() -> Self {
        Self { priority: 500 }
    }
}

impl Rule for NoCommandRule {
    fn name(&self) -> &str {
        "no_command"
    }

    fn priority(&self) -> u32 {
        self.priority
    }

    fn matches(&self, command: &Command) -> bool {
        // Check if command output shows "command not found"
        let output_lower = command.output.to_lowercase();

        if output_lower.contains("command not found")
            || output_lower.contains("not recognized")
            || output_lower.contains("is not recognized")
            || command.exit_code == Some(127)
        {
            if let Some(cmd) = command.script_parts.first() {
                let cmd_str = cmd.as_str();
                // Check exact typo map first
                if COMMAND_TYPOS.contains_key(cmd_str) {
                    return true;
                }
                // Fallback: try fuzzy matching against known commands
                for &known_cmd in KNOWN_COMMANDS {
                    if fuzzy::fuzzy_matches(cmd_str, known_cmd, MIN_FUZZY_SCORE) {
                        return true;
                    }
                }
            }
        }

        false
    }

    fn get_correction(&self, command: &Command) -> Option<String> {
        if let Some(cmd) = command.script_parts.first() {
            let cmd_str = cmd.as_str();

            // Try exact typo map first
            if let Some(correction) = COMMAND_TYPOS.get(cmd_str) {
                let rest = command.script_parts[1..].join(" ");
                if rest.is_empty() {
                    return Some(correction.to_string());
                }
                return Some(format!("{} {}", correction, rest));
            }

            // Fallback: fuzzy match against known commands
            for &known_cmd in KNOWN_COMMANDS {
                if let Some(_score) = fuzzy::fuzzy_match(cmd_str, known_cmd) {
                    let rest = command.script_parts[1..].join(" ");
                    if rest.is_empty() {
                        return Some(known_cmd.to_string());
                    }
                    return Some(format!("{} {}", known_cmd, rest));
                }
            }
        }

        None
    }
}
