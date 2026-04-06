//! Shell detection and setup

use anyhow::Result;
use tracing::info;

use crate::utils::platform;

/// Detected shell information
pub struct ShellInfo {
    /// Shell name/type
    pub shell_type: String,
    
    /// Shell path
    pub shell_path: String,
    
    /// Shell version (if detectable)
    pub version: Option<String>,
}

/// Detect the user's default shell
pub fn detect_shell() -> Result<ShellInfo> {
    // First try environment variable
    if let Ok(shell_path) = std::env::var("SHELL") {
        let shell_type = if shell_path.contains("zsh") {
            "zsh"
        } else if shell_path.contains("bash") {
            "bash"
        } else if shell_path.contains("fish") {
            "fish"
        } else {
            "sh"
        };

        info!("Detected shell from SHELL env: {} ({})", shell_type, shell_path);

        return Ok(ShellInfo {
            shell_type: shell_type.to_string(),
            shell_path,
            version: None,
        });
    }

    // Fall back to platform default
    let default_shell = platform::get_default_shell();
    let shell_type = if default_shell.contains("zsh") {
        "zsh"
    } else if default_shell.contains("bash") {
        "bash"
    } else if default_shell.contains("powershell") {
        "powershell"
    } else if default_shell.contains("cmd") {
        "cmd"
    } else {
        "unknown"
    };

    info!(
        "Using platform default shell: {} ({})",
        shell_type, default_shell
    );

    Ok(ShellInfo {
        shell_type: shell_type.to_string(),
        shell_path: default_shell.to_string(),
        version: None,
    })
}
