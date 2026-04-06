//! Voice input module
//!
//! Floating microphone button for speech-to-text

pub mod button;
mod capture;
mod cloud;
mod local;
pub mod postprocess;
pub mod transcriber;
