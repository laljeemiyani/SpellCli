//! Platform-specific utilities

/// Get the default shell for the current platform
pub fn get_default_shell() -> &'static str {
    if cfg!(target_os = "windows") {
        if cfg!(windows) {
            "powershell.exe"
        } else {
            "cmd.exe"
        }
    } else if cfg!(target_os = "macos") {
        "/bin/zsh"
    } else {
        "/bin/bash"
    }
}

/// Check if running on Windows
pub fn is_windows() -> bool {
    cfg!(target_os = "windows")
}

/// Check if running on macOS
pub fn is_macos() -> bool {
    cfg!(target_os = "macos")
}

/// Check if running on Linux
pub fn is_linux() -> bool {
    cfg!(target_os = "linux")
}
