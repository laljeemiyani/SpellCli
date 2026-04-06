//! Post-processing for transcribed text
//!
//! Fixes common misrecognitions and technical terms

use std::collections::HashMap;
use once_cell::sync::Lazy;

/// Common Whisper misrecognitions for technical terms
static COMMON_FIXES: Lazy<HashMap<&str, &str>> = Lazy::new(|| {
    let mut map = HashMap::new();
    
    // NPM-related
    map.insert("in pm", "npm");
    map.insert("NPM", "npm");
    map.insert("in pm install", "npm install");
    
    // Git-related
    map.insert("get hub", "GitHub");
    map.insert("git hub", "GitHub");
    map.insert("git commit", "git commit");
    
    // Docker-related
    map.insert("docker compose", "docker compose");
    map.insert("docker file", "Dockerfile");
    
    // Kubernetes
    map.insert("cue file", "kubectl");
    map.insert("cube control", "kubectl");
    map.insert("cube CTL", "kubectl");
    
    // Node.js
    map.insert("node JS", "Node.js");
    map.insert("node dot JS", "Node.js");
    
    // React
    map.insert("use effect", "useEffect");
    map.insert("use state", "useState");
    map.insert("use memo", "useMemo");
    map.insert("use callback", "useCallback");
    
    // General tech
    map.insert("express JS", "Express.js");
    map.insert("type script", "TypeScript");
    map.insert("java script", "JavaScript");
    
    map
});

/// Post-process transcribed text
pub fn post_process(text: &str) -> String {
    let mut result = text.to_string();
    
    // Apply common fixes
    for (wrong, correct) in COMMON_FIXES.iter() {
        result = result.replace(wrong, correct);
    }
    
    // Fix capitalization for common commands
    result = fix_command_capitalization(&result);
    
    result
}

/// Fix capitalization for common CLI commands
fn fix_command_capitalization(text: &str) -> String {
    // If text starts with common commands, ensure lowercase
    let commands = ["npm", "git", "docker", "node", "python", "cargo", "kubectl"];
    
    for cmd in commands {
        if text.to_lowercase().starts_with(cmd) {
            return format!("{}{}", cmd, &text[cmd.len()..]);
        }
    }
    
    text.to_string()
}
