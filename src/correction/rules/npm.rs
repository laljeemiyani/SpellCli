//! NPM command correction rules
//!
//! Handles common npm command typos

use crate::correction::engine::Command;
use crate::correction::rules::Rule;
use std::collections::HashMap;
use once_cell::sync::Lazy;

/// Common npm command typos
static NPM_TYPOS: Lazy<HashMap<&str, &str>> = Lazy::new(|| {
    let mut map = HashMap::new();
    
    map.insert("isntall", "install");
    map.insert("unistall", "uninstall");
    map.insert("intall", "install");
    map.insert("istall", "install");
    map.insert("instal", "install");
    
    map.insert("ru", "run");
    map.insert("rnu", "run");
    
    map.insert("build", "build");
    map.insert("buidl", "build");
    
    map.insert("tes", "test");
    map.insert("tets", "test");
    
    map.insert("lint", "lint");
    map.insert("lnit", "lint");
    
    map.insert("publis", "publish");
    map.insert("publsh", "publish");
    
    map
});

/// NPM rules collection
pub struct NpmRules {
    rules: Vec<Box<dyn Rule>>,
}

impl NpmRules {
    pub fn new() -> Self {
        let mut rules: Vec<Box<dyn Rule>> = Vec::new();
        
        rules.push(Box::new(NpmTypoRule::new()));
        
        Self { rules }
    }
    
    pub fn into_rules(self) -> Vec<Box<dyn Rule>> {
        self.rules
    }
}

/// Rule for correcting npm command typos
struct NpmTypoRule {
    priority: u32,
}

impl NpmTypoRule {
    fn new() -> Self {
        Self { priority: 800 }
    }
}

impl Rule for NpmTypoRule {
    fn name(&self) -> &str {
        "npm_typo"
    }
    
    fn priority(&self) -> u32 {
        self.priority
    }
    
    fn matches(&self, command: &Command) -> bool {
        // Only applies to npm commands
        if command.script_parts.first().map(|s| s != "npm").unwrap_or(true) {
            return false;
        }
        
        // Check if subcommand is a known typo
        if command.script_parts.len() >= 2 {
            let subcommand = &command.script_parts[1];
            return NPM_TYPOS.contains_key(subcommand.as_str());
        }
        
        false
    }
    
    fn get_correction(&self, command: &Command) -> Option<String> {
        if command.script_parts.len() >= 2 {
            let subcommand = &command.script_parts[1];
            if let Some(correction) = NPM_TYPOS.get(subcommand.as_str()) {
                let rest = command.script_parts[2..].join(" ");
                if rest.is_empty() {
                    return Some(format!("npm {}", correction));
                } else {
                    return Some(format!("npm {} {}", correction, rest));
                }
            }
        }
        
        None
    }
}
