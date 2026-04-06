//! PTY (Pseudo-Terminal) management
//!
//! Executes commands and captures output

use anyhow::Result;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use tracing::{info, debug};

/// Command executor
pub struct PtyManager {
    /// Current working directory
    cwd: String,
    
    /// Sender for command output
    tx: Option<mpsc::Sender<String>>,
    
    /// Receiver for command output
    rx: Option<mpsc::Receiver<String>>,
}

impl PtyManager {
    /// Create a new PTY manager
    pub fn new(_shell: &str) -> Self {
        let (tx, rx) = mpsc::channel();
        
        Self {
            cwd: std::env::current_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            tx: Some(tx),
            rx: Some(rx),
        }
    }
    
    /// Execute a command and return output
    pub fn execute_command(&self, command: &str) -> Result<String> {
        info!("Executing command: {}", command);
        
        let parts: Vec<&str> = if cfg!(target_os = "windows") {
            // On Windows, use cmd /c to execute
            vec!["cmd", "/c", command]
        } else {
            // On Unix, use sh -c
            vec!["sh", "-c", command]
        };
        
        let mut cmd = Command::new(parts[0]);
        cmd.args(&parts[1..]);
        cmd.stdin(Stdio::null());      // No stdin available
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        cmd.current_dir(&self.cwd);
        
        let output = cmd.output()?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        
        let mut result = String::new();
        if !stdout.is_empty() {
            result.push_str(&stdout);
        }
        if !stderr.is_empty() {
            if !result.is_empty() {
                result.push('\n');
            }
            result.push_str(&stderr);
        }
        
        debug!("Command output ({} bytes)", result.len());
        Ok(result)
    }
    
    /// Change directory
    pub fn change_dir(&mut self, dir: &str) -> Result<()> {
        let new_dir = if cfg!(target_os = "windows") {
            if dir.contains(':') {
                // Absolute path with drive
                dir.to_string()
            } else {
                format!("{}\\{}", self.cwd, dir)
            }
        } else {
            if dir.starts_with('/') {
                dir.to_string()
            } else {
                format!("{}/{}", self.cwd, dir)
            }
        };
        
        // Check if directory exists
        if std::path::Path::new(&new_dir).exists() {
            self.cwd = new_dir;
            std::env::set_current_dir(&self.cwd)?;
            info!("Changed directory to: {}", self.cwd);
        } else {
            anyhow::bail!("Directory not found: {}", dir);
        }
        
        Ok(())
    }
    
    /// Get current working directory
    pub fn get_cwd(&self) -> &str {
        &self.cwd
    }
    
    /// Get output from background commands
    pub fn get_output(&self) -> Option<String> {
        self.rx.as_ref().and_then(|rx| rx.try_recv().ok())
    }
}
