//! SpellCli - A custom terminal emulator with real-time spell checking and voice input
//!
//! SpellCli provides a Grammarly-like experience for terminal users:
//! - Real-time spell checking as you type
//! - Voice input via floating microphone button
//! - Command autocorrection for common mistakes
//! - Full compatibility with Qwen Code, Claude Code, and all CLI tools

pub mod app;
pub mod config;
pub mod correction;
pub mod input;
pub mod spellcheck;
pub mod terminal;
pub mod ui;
pub mod utils;
pub mod voice;
