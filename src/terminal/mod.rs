//! Terminal emulator structure
//!
//! Handles command execution and display

#![allow(dead_code)]

mod grid;
pub mod pty;
mod renderer;
mod shell;

use anyhow::Result;
use eframe::egui;
use tracing::info;

use crate::config::schema::Config;
use crate::terminal::grid::TerminalGrid;
use crate::terminal::pty::PtyManager;
use crate::terminal::renderer::TerminalRenderer;
use crate::terminal::shell::ShellInfo;

/// Terminal emulator
pub struct Terminal {
    /// PTY manager (command executor)
    pty_manager: Option<PtyManager>,

    /// Shell information
    shell_info: ShellInfo,

    /// Current input buffer
    pub input_buffer: String,

    /// Terminal output lines
    output_lines: Vec<String>,

    /// Terminal grid for structured rendering
    grid: TerminalGrid,

    /// Terminal renderer for themed output
    grid_renderer: TerminalRenderer,

    /// Prompt string
    prompt: String,

    /// Configuration
    config: Config,

    /// Command history
    history: Vec<String>,

    /// Current position in history (-1 means not in history, at current input)
    history_index: i32,
}

impl Terminal {
    /// Create a new terminal instance
    pub fn new(config: &Config) -> Result<Self> {
        info!("Initializing terminal emulator");

        // Detect shell
        let shell_info = shell::detect_shell()?;
        info!("Detected shell: {}", shell_info.shell_type);

        // Create PTY manager
        let pty_manager = Some(PtyManager::new(&shell_info.shell_path));

        // Build initial prompt
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        let prompt = if cfg!(target_os = "windows") {
            // Extract drive letter (e.g., "E:" from "E:\Projects\SpellCli")
            let drive = if cwd.len() >= 2 && cwd.chars().nth(1) == Some(':') {
                format!("{}>", &cwd[0..2])
            } else {
                "C:>".to_string()
            };
            drive
        } else {
            format!("$ ")
        };

        let mut output_lines = Vec::new();
        output_lines.push("SpellCli Terminal v0.1.0".to_string());
        output_lines.push("Type commands below. Spell check is active!".to_string());
        output_lines.push(String::new());

        // Initialize grid with default size (will be updated on first render)
        let grid = TerminalGrid::new(80, 24);
        let grid_renderer = TerminalRenderer::new();

        Ok(Self {
            pty_manager,
            shell_info,
            input_buffer: String::new(),
            output_lines,
            grid,
            grid_renderer,
            prompt,
            config: config.clone(),
            history: Vec::new(),
            history_index: -1,
        })
    }

    /// Initialize the terminal
    pub fn init(&mut self) -> Result<()> {
        // Show welcome message
        self.output_lines.push("Ready!".to_string());
        self.output_lines.push(String::new());
        Ok(())
    }

    /// Render the terminal UI and return the input field response
    pub fn render(&mut self, ctx: &egui::Context) -> Option<egui::Response> {
        // Sync grid with current output lines for structured rendering
        self.sync_grid();

        let mut input_response: Option<egui::Response> = None;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                // Header bar
                ui.horizontal(|ui| {
                    ui.heading("SpellCli Terminal");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("Shell: {}", self.shell_info.shell_type));
                    });
                });
                ui.separator();

                // Terminal output area
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .auto_shrink(true)
                    .show(ui, |ui| {
                        ui.style_mut().override_font_id = Some(egui::FontId::monospace(13.0));

                        for line in &self.output_lines {
                            if line.starts_with("SpellCli") {
                                ui.colored_label(egui::Color32::LIGHT_GREEN, line);
                            } else if line.contains("error")
                                || line.contains("Error")
                                || line.starts_with("cd:")
                            {
                                ui.colored_label(egui::Color32::LIGHT_RED, line);
                            } else if line.starts_with("💡") {
                                ui.colored_label(egui::Color32::YELLOW, line);
                            } else {
                                ui.label(line);
                            }
                        }
                    });

                ui.separator();

                // Command input area - clickable text edit
                ui.horizontal(|ui| {
                    // Prompt label
                    ui.colored_label(egui::Color32::GREEN, self.get_prompt());

                    // Input field: no frame/box, just plain text on dark background
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.input_buffer)
                            .font(egui::FontId::monospace(14.0))
                            .desired_width(ui.available_width() - 50.0)
                            .hint_text("Type a command...")
                            .text_color(egui::Color32::WHITE)
                            .frame(false), // Remove the background box/frame
                    );

                    // Ensure the input box is focused so typing appears immediately
                    if !response.has_focus() {
                        response.request_focus();
                    }

                    input_response = Some(response.clone());
                });

                // Instructions footer
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("E:\\Projects\\SpellCli> ")
                            .monospace()
                            .color(egui::Color32::GREEN),
                    );

                    ui.add(
                        egui::TextEdit::singleline(&mut self.input_buffer)
                            .font(egui::FontId::monospace(14.0))
                            .frame(false)
                            .desired_width(ui.available_width()),
                    );
                });
            });
        });

        input_response
    }

    /// Get the current prompt
    fn get_prompt(&self) -> String {
        if let Some(pty) = &self.pty_manager {
            let cwd = pty.get_cwd();

            if cfg!(target_os = "windows") {
                // Show full path on Windows (e.g., "E:\Projects\SpellCli> ")
                format!("{}> ", cwd)
            } else {
                // On Unix, show user@directory format
                let dir_name = std::path::Path::new(cwd)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or(cwd.to_string());
                format!("{}@{} $ ", "user", dir_name)
            }
        } else {
            "> ".to_string()
        }
    }

    /// Execute the current command
    pub fn execute_command(&mut self) {
        let cmd = self.input_buffer.trim().to_string();

        if cmd.is_empty() {
            // Don't add anything for empty commands
            self.input_buffer.clear();
            return;
        }

        // Add to history
        self.history.push(cmd.clone());
        self.history_index = -1; // Reset history position

        // Show command in output (with current prompt)
        // self.output_lines
        //     .push(format!("{}{}", self.get_prompt(), cmd));

        // Handle cd command specially
        if cmd.starts_with("cd ") || cmd.starts_with("chdir ") {
            let dir = cmd
                .trim_start_matches("cd ")
                .trim_start_matches("chdir ")
                .trim_matches('"')
                .trim_matches('\'');

            if let Some(pty) = &mut self.pty_manager {
                match pty.change_dir(dir) {
                    Ok(_) => {
                        // Directory changed successfully
                    }
                    Err(e) => {
                        self.output_lines.push(format!("cd: {}", e));
                    }
                }
            }
        } else if cmd == "cd" || cmd == "chdir" {
            // cd with no args - just show prompt
        } else if cmd == "cls" || cmd == "clear" {
            // Clear screen
            self.output_lines.clear();
        } else {
            // Execute command via PTY
            if let Some(pty) = &self.pty_manager {
                match pty.execute_command(&cmd) {
                    Ok(output) => {
                        if !output.is_empty() {
                            // Split output into lines
                            for line in output.lines() {
                                self.output_lines.push(line.to_string());
                            }
                        }
                    }
                    Err(e) => {
                        self.output_lines.push(format!("Error: {}", e));
                    }
                }
            }
        }

        // Clear input buffer
        self.input_buffer.clear();
    }

    /// Add output line
    pub fn add_output(&mut self, line: &str) {
        self.output_lines.push(line.to_string());
    }

    /// Navigate history up (previous command)
    pub fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }

        // If not in history, start from the end
        if self.history_index < 0 {
            self.history_index = (self.history.len() - 1) as i32;
        } else if self.history_index > 0 {
            self.history_index -= 1;
        }

        if self.history_index >= 0 && (self.history_index as usize) < self.history.len() {
            self.input_buffer = self.history[self.history_index as usize].clone();
        }
    }

    /// Navigate history down (next command)
    pub fn history_down(&mut self) {
        if self.history.is_empty() {
            return;
        }

        if self.history_index >= 0 {
            self.history_index += 1;

            if (self.history_index as usize) < self.history.len() {
                self.input_buffer = self.history[self.history_index as usize].clone();
            } else {
                // Went past the end, clear the input
                self.history_index = -1;
                self.input_buffer.clear();
            }
        }
    }

    /// Write input to the terminal
    pub fn write_input(&mut self, input: &str) -> Result<()> {
        // Commands are executed via execute_command, but this method
        // can be used for streaming input in the future
        if !input.is_empty() {
            self.input_buffer.push_str(input);
        }
        Ok(())
    }

    /// Update the input buffer
    pub fn update_input(&mut self, buffer: &str) {
        self.input_buffer = buffer.to_string();
    }

    /// Handle resize
    pub fn resize(&mut self, rows: u16, cols: u16) -> Result<()> {
        self.grid.resize(cols, rows);
        Ok(())
    }

    /// Sync the terminal grid with output lines
    fn sync_grid(&mut self) {
        // Populate grid with output lines (truncated to grid width)
        let grid_width = self.grid.width as usize;
        let grid_rows: Vec<String> = self.output_lines
            .iter()
            .map(|line| line.chars().take(grid_width).collect())
            .collect();
        // Ensure grid height matches output lines
        let mut final_rows = grid_rows;
        while final_rows.len() < self.grid.height as usize {
            final_rows.push(String::new());
        }
        self.grid.rows = final_rows;
    }
}
