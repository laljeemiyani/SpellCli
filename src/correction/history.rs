//! Shell history parser
//!
//! Reads and analyzes shell command history for better suggestions

#![allow(dead_code)]

use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use tracing::{info, warn};

/// Represents a single history entry
#[derive(Debug, Clone)]
pub struct HistoryEntry {
    /// The command that was executed
    pub command: String,
    
    /// Timestamp (if available)
    pub timestamp: Option<u64>,
    
    /// How many times this command appears in history
    pub frequency: u32,
}

/// Shell history manager
pub struct ShellHistory {
    /// All history entries
    entries: Vec<HistoryEntry>,
    
    /// Command frequency map
    frequency_map: HashMap<String, u32>,
}

impl ShellHistory {
    /// Create a new shell history instance
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            frequency_map: HashMap::new(),
        }
    }
    
    /// Load history from the current shell's history file
    pub fn load(&mut self) -> Result<()> {
        info!("Loading shell history");
        
        // Try to detect shell and load appropriate history file
        if let Ok(shell) = std::env::var("SHELL") {
            if shell.contains("zsh") {
                return self.load_zsh_history();
            } else if shell.contains("bash") {
                return self.load_bash_history();
            }
        }
        
        // Try PowerShell on Windows
        if cfg!(target_os = "windows") {
            return self.load_powershell_history();
        }
        
        warn!("Could not detect shell, trying default locations");
        self.load_default_history()
    }
    
    /// Get the most frequent commands
    pub fn get_frequent_commands(&self, limit: usize) -> Vec<(&String, &u32)> {
        let mut freq_vec: Vec<(&String, &u32)> = self.frequency_map.iter().collect();
        freq_vec.sort_by(|a, b| b.1.cmp(a.1));
        freq_vec.truncate(limit);
        freq_vec
    }
    
    /// Check if a command exists in history
    pub fn contains_command(&self, command: &str) -> bool {
        self.frequency_map.contains_key(command)
    }
    
    /// Get frequency of a command
    pub fn get_frequency(&self, command: &str) -> u32 {
        *self.frequency_map.get(command).unwrap_or(&0)
    }
    
    /// Get similar commands from history
    pub fn get_similar_commands(&self, command: &str) -> Vec<String> {
        let command_lower = command.to_lowercase();
        let mut similar: Vec<String> = Vec::new();
        
        for (cmd, _) in &self.frequency_map {
            let cmd_lower = cmd.to_lowercase();
            
            // Check if commands share a common prefix or pattern
            if command_lower.starts_with(&cmd_lower)
                || cmd_lower.starts_with(&command_lower)
                || self.calculate_similarity(&command_lower, &cmd_lower) > 0.5
            {
                similar.push(cmd.clone());
            }
        }
        
        similar.sort_by(|a, b| {
            let freq_a = self.get_frequency(a);
            let freq_b = self.get_frequency(b);
            freq_b.cmp(&freq_a)
        });
        
        similar
    }
    
    // Private methods for loading different shell histories
    
    fn load_zsh_history(&mut self) -> Result<()> {
        let home_dir = directories::BaseDirs::new()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;
        
        let history_path = home_dir.home_dir().join(".zsh_history");
        
        if history_path.exists() {
            self.parse_history_file(&history_path, true)?;
        } else {
            warn!("Zsh history file not found at: {:?}", history_path);
        }
        
        Ok(())
    }
    
    fn load_bash_history(&mut self) -> Result<()> {
        let home_dir = directories::BaseDirs::new()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;
        
        let history_path = home_dir.home_dir().join(".bash_history");
        
        if history_path.exists() {
            self.parse_history_file(&history_path, false)?;
        } else {
            warn!("Bash history file not found at: {:?}", history_path);
        }
        
        Ok(())
    }
    
    fn load_powershell_history(&mut self) -> Result<()> {
        // PowerShell history is accessed via Get-History command
        // For now, we'll skip this as it requires running PowerShell
        warn!("PowerShell history loading not yet implemented");
        Ok(())
    }
    
    fn load_default_history(&mut self) -> Result<()> {
        // Try common locations
        let home_dir = directories::BaseDirs::new()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;
        
        let possible_paths = vec![
            home_dir.home_dir().join(".zsh_history"),
            home_dir.home_dir().join(".bash_history"),
            home_dir.home_dir().join(".history"),
        ];
        
        for path in possible_paths {
            if path.exists() {
                self.parse_history_file(&path, path.extension().map_or(false, |ext| ext == "zsh"))?;
                break;
            }
        }
        
        Ok(())
    }
    
    fn parse_history_file(&mut self, path: &PathBuf, is_zsh: bool) -> Result<()> {
        let content = std::fs::read_to_string(path)?;
        
        for line in content.lines() {
            let line = line.trim();
            
            if line.is_empty() {
                continue;
            }
            
            if is_zsh {
                // Zsh format: : <timestamp>:<duration>;<command>
                if line.starts_with(':') {
                    if let Some(cmd_start) = line.find(';') {
                        let command = line[cmd_start + 1..].to_string();
                        self.add_entry(command, None);
                    }
                } else {
                    // Simple command line
                    self.add_entry(line.to_string(), None);
                }
            } else {
                // Bash format: just commands (or with #timestamp)
                if line.starts_with('#') {
                    // Could be timestamp or comment
                    continue;
                } else {
                    self.add_entry(line.to_string(), None);
                }
            }
        }
        
        info!(
            "Loaded {} commands from history file: {:?}",
            self.entries.len(),
            path
        );
        
        Ok(())
    }
    
    fn add_entry(&mut self, command: String, timestamp: Option<u64>) {
        // Update frequency map
        let freq = self.frequency_map.entry(command.clone()).or_insert(0);
        *freq += 1;
        
        self.entries.push(HistoryEntry {
            command,
            timestamp,
            frequency: *freq,
        });
    }
    
    fn calculate_similarity(&self, a: &str, b: &str) -> f32 {
        if a.is_empty() || b.is_empty() {
            return 0.0;
        }
        
        let distance = levenshtein::levenshtein(a, b);
        let max_len = a.len().max(b.len());
        
        1.0 - (distance as f32 / max_len as f32)
    }
}
