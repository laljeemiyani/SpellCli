//! Git command correction rules
//!
//! Handles common git typos and missing flags

use crate::correction::engine::Command;
use crate::correction::rules::Rule;
use std::collections::HashMap;
use once_cell::sync::Lazy;

/// Common git command typos
static GIT_TYPOS: Lazy<HashMap<&str, &str>> = Lazy::new(|| {
    let mut map = HashMap::new();
    
    map.insert("brnch", "branch");
    map.insert("branck", "branch");
    map.insert("banch", "branch");
    
    map.insert("cmmit", "commit");
    map.insert("comit", "commit");
    map.insert("commmit", "commit");
    map.insert("commt", "commit");
    
    map.insert("pus", "push");
    map.insert("puch", "push");
    map.insert("phsh", "push");
    
    map.insert("pul", "pull");
    map.insert("pll", "pull");
    
    map.insert("merg", "merge");
    map.insert("mrege", "merge");
    
    map.insert("chekout", "checkout");
    map.insert("checkou", "checkout");
    map.insert("chckout", "checkout");
    
    map.insert("statsu", "status");
    map.insert("statu", "status");
    map.insert("stauts", "status");
    
    map.insert("clnoe", "clone");
    map.insert("clon", "clone");
    
    map.insert("inir", "init");
    map.insert("inti", "init");
    
    map.insert("lg", "log");
    map.insert("loog", "log");
    
    map
});

/// Git rules collection
pub struct GitRules {
    rules: Vec<Box<dyn Rule>>,
}

impl GitRules {
    pub fn new() -> Self {
        let mut rules: Vec<Box<dyn Rule>> = Vec::new();
        
        rules.push(Box::new(GitTypoRule::new()));
        rules.push(Box::new(GitPushRule::new()));
        
        Self { rules }
    }
    
    pub fn into_rules(self) -> Vec<Box<dyn Rule>> {
        self.rules
    }
}

/// Rule for correcting git command typos
struct GitTypoRule {
    priority: u32,
}

impl GitTypoRule {
    fn new() -> Self {
        Self { priority: 700 }
    }
}

impl Rule for GitTypoRule {
    fn name(&self) -> &str {
        "git_typo"
    }
    
    fn priority(&self) -> u32 {
        self.priority
    }
    
    fn matches(&self, command: &Command) -> bool {
        // Only applies to git commands
        if command.script_parts.first().map(|s| s != "git").unwrap_or(true) {
            return false;
        }
        
        // Check if subcommand is a known typo
        if command.script_parts.len() >= 2 {
            let subcommand = &command.script_parts[1];
            return GIT_TYPOS.contains_key(subcommand.as_str());
        }
        
        false
    }
    
    fn get_correction(&self, command: &Command) -> Option<String> {
        if command.script_parts.len() >= 2 {
            let subcommand = &command.script_parts[1];
            if let Some(correction) = GIT_TYPOS.get(subcommand.as_str()) {
                let rest = command.script_parts[2..].join(" ");
                if rest.is_empty() {
                    return Some(format!("git {}", correction));
                } else {
                    return Some(format!("git {} {}", correction, rest));
                }
            }
        }
        
        None
    }
}

/// Rule for adding --set-upstream to git push
struct GitPushRule {
    priority: u32,
}

impl GitPushRule {
    fn new() -> Self {
        Self { priority: 750 }
    }
}

impl Rule for GitPushRule {
    fn name(&self) -> &str {
        "git_push"
    }
    
    fn priority(&self) -> u32 {
        self.priority
    }
    
    fn matches(&self, command: &Command) -> bool {
        // Check if it's a git push command
        if !command.script.contains("git push") {
            return false;
        }
        
        // Check if output shows upstream error
        command.output_contains("set the upstream branch")
            || command.output_contains("no upstream branch")
            || command.output_contains("The current branch")
    }
    
    fn get_correction(&self, command: &Command) -> Option<String> {
        // Extract branch name if possible
        let branch = extract_branch_name(&command.script);
        
        if command.script.contains("--set-upstream") {
            return None; // Already has the flag
        }
        
        if let Some(branch_name) = branch {
            Some(format!(
                "git push --set-upstream origin {}",
                branch_name
            ))
        } else {
            Some("git push --set-upstream origin HEAD".to_string())
        }
    }
}

/// Extract branch name from git command
fn extract_branch_name(script: &str) -> Option<String> {
    // Try to extract branch from "git push origin <branch>"
    let parts: Vec<&str> = script.split_whitespace().collect();
    
    for (i, part) in parts.iter().enumerate() {
        if *part == "origin" && i + 1 < parts.len() {
            return Some(parts[i + 1].to_string());
        }
    }
    
    None
}
