//! SpellCli - A custom terminal emulator with real-time spell checking and voice input
//!
//! SpellCli provides a Grammarly-like experience for terminal users:
//! - Real-time spell checking as you type
//! - Voice input via floating microphone button
//! - Command autocorrection for common mistakes
//! - Full compatibility with Qwen Code, Claude Code, and all CLI tools

mod app;
mod config;
mod correction;
mod input;
mod spellcheck;
mod terminal;
mod ui;
mod utils;
mod voice;

use anyhow::Result;
use tracing::info;

fn main() -> Result<()> {
    // Initialize logging
    utils::logger::init()?;
    
    info!("SpellCli starting up");
    
    // Load configuration
    let config = config::loader::load()?;
    
    // Initialize and run the application
    app::run(config)?;
    
    Ok(())
}
