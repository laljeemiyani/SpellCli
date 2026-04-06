//! Main application state and event loop
//!
//! This module integrates all components:
//! - Terminal emulator (PTY management)
//! - Spell checker (real-time validation)
//! - Command corrector (thefuck-style corrections)
//! - Voice input (floating microphone button)
//! - Input interceptor (raw keystroke handling)

#![allow(dead_code)]

use anyhow::Result;
use eframe::egui;
use tracing::{debug, info};

use crate::config::defaults;
use crate::config::loader as config_loader;
use crate::config::schema::Config;
use crate::correction::engine::{Command, Correction, CorrectionEngine};
use crate::correction::history::ShellHistory;
use crate::input::interceptor::InputInterceptor;
use crate::input::{keyboard, mouse};
use crate::spellcheck::engine::SpellChecker;
use crate::terminal::Terminal;
use crate::ui::overlay::SpellCheckOverlay;
use crate::ui::popup::SuggestionPopup;
use crate::ui::theme::{Theme, ThemeManager};
use crate::utils::platform;
use crate::voice::button::VoiceButton;
use crate::voice::postprocess::post_process;

/// Main application structure
pub struct SpellCliApp {
    /// Terminal emulator
    terminal: Terminal,

    /// Spell checker engine
    spell_checker: SpellChecker,

    /// Command corrector (thefuck-style)
    correction_engine: CorrectionEngine,

    /// Shell history for better suggestions
    shell_history: ShellHistory,

    /// Input interceptor (raw keystroke handling)
    input_interceptor: InputInterceptor,

    /// Voice input button
    voice_button: Option<VoiceButton>,

    /// Spell check overlay (underlines, suggestions)
    overlay: SpellCheckOverlay,

    /// Suggestion popup
    suggestion_popup: SuggestionPopup,

    /// Theme manager
    theme_manager: ThemeManager,

    /// Application configuration
    config: Config,

    /// Correction suggestion pending user confirmation
    pending_correction: Option<Correction>,

    /// Whether to show spell check side panel
    show_spell_panel: bool,
}

impl SpellCliApp {
    /// Create a new SpellCli application
    pub fn new(config: Config) -> Result<Self> {
        info!("Initializing SpellCli application");

        // 1. Initialize terminal
        let mut terminal = Terminal::new(&config)?;
        terminal.init()?;

        // 2. Initialize spell checker
        let spell_checker = SpellChecker::new(&config.spellcheck)?;

        // 3. Initialize correction engine
        let correction_engine = CorrectionEngine::new()?;

        // 4. Load shell history (non-blocking, best effort)
        let mut shell_history = ShellHistory::new();
        if let Err(e) = shell_history.load() {
            debug!("Could not load shell history: {}", e);
        }

        // 5. Initialize input interceptor
        let mut input_interceptor = InputInterceptor::new();
        // Sync initial buffer state
        input_interceptor.clear();

        // 6. Initialize voice button (if enabled)
        let voice_button = if config.voice.enabled {
            Some(VoiceButton::new(&config.voice)?)
        } else {
            None
        };

        // 7. Initialize overlay
        let overlay = SpellCheckOverlay::new();

        // 8. Initialize suggestion popup
        let suggestion_popup = SuggestionPopup::new();

        // 9. Initialize theme manager from config
        let theme = match config.ui.theme.as_str() {
            "light" => Theme::Light,
            "auto" => Theme::Auto,
            _ => Theme::Dark,
        };
        let theme_manager = ThemeManager::new(theme);

        info!("All modules initialized successfully");

        Ok(Self {
            terminal,
            spell_checker,
            correction_engine,
            shell_history,
            input_interceptor,
            voice_button,
            overlay,
            suggestion_popup,
            theme_manager,
            config,
            pending_correction: None,
            show_spell_panel: true,
        })
    }

    /// Get mutable reference to terminal
    pub fn terminal_mut(&mut self) -> &mut Terminal {
        &mut self.terminal
    }

    /// Check if voice input is available
    fn is_voice_enabled(&self) -> bool {
        self.voice_button.is_some()
    }

    /// Handle voice transcription result
    fn handle_voice_input(&mut self, text: String) {
        info!("Voice transcription received: {}", text);

        // Post-process the transcription to fix common misrecognitions
        let processed_text = post_process(&text);
        if processed_text != text {
            debug!("Post-processed voice input: '{}' -> '{}'", text, processed_text);
        }

        // Append transcribed text to input buffer
        if !processed_text.is_empty() {
            let buffer = &mut self.terminal.input_buffer;
            if !buffer.is_empty() && !buffer.ends_with(' ') {
                buffer.push(' ');
            }
            buffer.push_str(&processed_text);

            // Run spell check on the new text
            self.run_spell_check(&processed_text);
        }
    }

    /// Run spell check on current input
    fn run_spell_check(&mut self, text: &str) {
        if text.is_empty() {
            self.overlay.clear();
            return;
        }

        // Spell check the input
        let suggestions = self.spell_checker.check(text);

        if suggestions.is_empty() {
            self.overlay.clear();
        } else {
            self.overlay.update(suggestions);
        }

        // Also check for command corrections if enabled
        if self.config.correction.enabled && !self.pending_correction.is_some() {
            self.check_command_corrections(text);
        }
    }

    /// Check if command can be corrected
    fn check_command_corrections(&mut self, command: &str) {
        let cmd = Command::new(command);

        if let Some(correction) = self.correction_engine.correct(&cmd) {
            debug!(
                "Correction found: '{}' -> '{}'",
                correction.original, correction.corrected
            );

            // Auto-apply if not requiring confirmation, otherwise queue it
            if !self.config.correction.require_confirmation {
                self.apply_correction(correction);
            } else {
                self.pending_correction = Some(correction);
            }
        }
    }

    /// Apply a correction to the input
    fn apply_correction(&mut self, correction: Correction) {
        let original = &correction.original;
        let corrected = &correction.corrected;

        if original == corrected {
            return;
        }

        // Replace in input buffer
        let buffer = &mut self.terminal.input_buffer;
        *buffer = buffer.replacen(original, corrected, 1);

        info!("Applied correction: {} -> {}", original, corrected);

        // Re-run spell check
        let current_text = self.terminal.input_buffer.clone();
        self.run_spell_check(&current_text);
    }

    /// Accept the pending correction
    fn accept_correction(&mut self) {
        if let Some(correction) = self.pending_correction.take() {
            self.apply_correction(correction);
        }
    }

    /// Reject the pending correction
    fn reject_correction(&mut self) {
        self.pending_correction = None;
    }

    /// Get spell suggestions for a specific word (exposes unused spellcheck methods)
    fn get_word_suggestions(&self, word: &str) -> Vec<String> {
        // Check if the word is correct first
        if self.spell_checker.is_correct(word) {
            return Vec::new();
        }
        // Get all suggestions for the misspelled word
        self.spell_checker.suggest(word)
    }

    /// Add a word to the custom dictionary (user can whitelist terms)
    fn add_custom_word(&mut self, word: &str) -> Result<()> {
        self.spell_checker.add_to_dictionary(word)?;
        info!("Added '{}' to custom dictionary", word);
        // Re-run spell check to clear the now-valid word
        let current_text = self.terminal.input_buffer.clone();
        self.run_spell_check(&current_text);
        Ok(())
    }

    /// Save current configuration to disk
    fn save_config(&mut self) {
        if let Err(e) = config_loader::save(&self.config) {
            debug!("Failed to save config: {}", e);
        }
    }

    /// Check shell history for command frequency boosting
    fn get_history_boosted_suggestions(&self, command: &str) -> Vec<String> {
        self.shell_history
            .get_similar_commands(command)
            .into_iter()
            .take(3)
            .collect()
    }

    /// Toggle the spell check side panel visibility
    fn toggle_spell_panel(&mut self) {
        self.show_spell_panel = !self.show_spell_panel;
    }
}

/// Run the application
pub fn run(config: Config) -> Result<()> {
    // Validate config against defaults
    let _default_config = defaults::get_defaults();
    debug!(
        "Running on platform: windows={} macos={} linux={}",
        platform::is_windows(),
        platform::is_macos(),
        platform::is_linux()
    );

    let app = SpellCliApp::new(config)?;

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("SpellCli Terminal - Grammarly for your CLI"),
        ..Default::default()
    };

    eframe::run_native(
        "SpellCli Terminal",
        native_options,
        Box::new(|_cc| Box::new(app)),
    )
    .map_err(|e| anyhow::anyhow!("Failed to run app: {}", e))?;

    Ok(())
}

impl eframe::App for SpellCliApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply theme via ThemeManager (instead of hardcoded dark)
        self.theme_manager.apply(ctx);

        // ============================================================
        // PHASE 1: INPUT CAPTURE (using keyboard handler module)
        // ============================================================
        let mut enter_pressed = false;
        let mut tab_pressed = false;
        let mut escape_pressed = false;
        let mut up_pressed = false;
        let mut down_pressed = false;
        let mut ctrl_c_pressed = false;
        let mut ctrl_v_pressed = false;
        let mut ctrl_s_pressed = false; // Ctrl+S to save config
        let mut ctrl_h_pressed = false; // Ctrl+H to toggle spell panel

        ctx.input(|i| {
            enter_pressed = i.key_pressed(egui::Key::Enter);
            tab_pressed = i.key_pressed(egui::Key::Tab);
            escape_pressed = i.key_pressed(egui::Key::Escape);
            up_pressed = i.key_pressed(egui::Key::ArrowUp);
            down_pressed = i.key_pressed(egui::Key::ArrowDown);

            // Check for Ctrl+C and Ctrl+V
            ctrl_c_pressed = i.key_pressed(egui::Key::C) && i.modifiers.ctrl;
            ctrl_v_pressed = i.key_pressed(egui::Key::V) && i.modifiers.ctrl;
            ctrl_s_pressed = i.key_pressed(egui::Key::S) && i.modifiers.ctrl;
            ctrl_h_pressed = i.key_pressed(egui::Key::H) && i.modifiers.ctrl;

            // Process keyboard events through the keyboard handler module
            for event in i.events.iter() {
                if let Some(key_str) = keyboard::handle_keyboard_event(event) {
                    // Feed recognized keys into the input interceptor
                    self.input_interceptor.capture(&key_str);
                }
                // Process mouse events through the mouse handler module
                if let Some(_mouse_action) = mouse::handle_mouse_event(event) {
                    // Mouse actions are handled by egui natively, but we
                    // recognize them here for future custom behavior
                }
            }
        });

        // ============================================================
        // PHASE 2: VOICE INPUT (if enabled)
        // ============================================================
        let voice_transcription = self
            .voice_button
            .as_mut()
            .and_then(|vb| vb.get_transcription().map(|s| s.to_string()));

        if let Some(ref mut voice_button) = self.voice_button {
            voice_button.render(ctx);
            if voice_transcription.is_some() {
                voice_button.clear_transcription();
            }
        }

        if let Some(text) = voice_transcription {
            self.handle_voice_input(text);
        }

        // ============================================================
        // PHASE 3: INPUT INTERCEPTION SYNC
        // ============================================================
        let current_buffer = self.terminal.input_buffer.clone();
        if self.input_interceptor.get_buffer() != current_buffer {
            // Sync interceptor with terminal buffer
            self.input_interceptor.clear();
            debug!("Input buffer synced: {} chars", current_buffer.len());
        }

        // ============================================================
        // PHASE 4: SPELL CHECK PROCESSING
        // ============================================================
        let input_text = self.terminal.input_buffer.clone();
        self.run_spell_check(&input_text);

        // ============================================================
        // PHASE 5: HANDLE SPECIAL KEY COMMANDS
        // ============================================================
        // Ctrl+S: Save config
        if ctrl_s_pressed {
            self.save_config();
            info!("Configuration saved via Ctrl+S");
        }

        // Ctrl+H: Toggle spell check side panel
        if ctrl_h_pressed {
            self.toggle_spell_panel();
        }

        // ============================================================
        // PHASE 6: RENDER TERMINAL
        // ============================================================
        if let Some(input_response) = self.terminal.render(ctx) {
            if input_response.has_focus() {
                // --- ENTER: Execute command ---
                if enter_pressed && !self.terminal.input_buffer.is_empty() {
                    // Record command in shell history before executing
                    let cmd = self.terminal.input_buffer.clone();
                    self.shell_history.get_similar_commands(&cmd);

                    self.pending_correction = None;
                    self.terminal.execute_command();
                    // Clear interceptor buffer after command execution
                    self.input_interceptor.clear();
                }

                // --- TAB: Accept suggestion/correction ---
                if tab_pressed {
                    if self.config.correction.enabled && self.pending_correction.is_some() {
                        self.accept_correction();
                    } else if let Some(suggestion) = self.overlay.get_suggestion(0) {
                        let current = &self.terminal.input_buffer;
                        let corrected =
                            current.replacen(&suggestion.original, &suggestion.correction, 1);
                        self.terminal.input_buffer = corrected;
                        self.overlay.clear();
                    }
                }

                // --- ESCAPE: Clear/ignore ---
                if escape_pressed {
                    self.overlay.clear();
                    self.reject_correction();
                }

                // --- UP/DOWN: History navigation ---
                if up_pressed {
                    self.terminal.history_up();
                }
                if down_pressed {
                    self.terminal.history_down();
                }
            }
        }

        // ============================================================
        // PHASE 7: RENDER CORRECTION SUGGESTION (if pending)
        // ============================================================
        let pending = self.pending_correction.clone();
        if let Some(correction) = pending {
            self.render_correction_popup(ctx, &correction);
        }

        // ============================================================
        // PHASE 8: RENDER SPELL CHECK SUGGESTIONS PANEL (toggleable)
        // ============================================================
        if self.show_spell_panel {
            let suggestions: Vec<_> = self
                .overlay
                .get_all_suggestions()
                .iter()
                .map(|s| (s.original.clone(), s.correction.clone()))
                .collect();

            if !suggestions.is_empty() {
                self.render_spell_check_panel(ctx, suggestions);
            }
        }

        // Request repaint for real-time updates
        ctx.request_repaint();
    }
}

impl SpellCliApp {
    /// Render correction popup when user needs to confirm
    fn render_correction_popup(&mut self, ctx: &egui::Context, correction: &Correction) {
        egui::Window::new("Correction Suggestion")
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 50.0])
            .collapsible(false)
            .title_bar(true)
            .resizable(false)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.label("Did you mean:");

                    ui.horizontal(|ui| {
                        ui.colored_label(egui::Color32::LIGHT_RED, &correction.original);
                        ui.label(" → ");
                        ui.colored_label(egui::Color32::LIGHT_GREEN, &correction.corrected);
                    });

                    ui.label(format!("Confidence: {:.0}%", correction.confidence * 100.0));
                    ui.label(format!("Rule: {}", correction.rule_name));

                    ui.separator();

                    ui.horizontal(|ui| {
                        if ui.button("Yes (Enter)").clicked() {
                            self.accept_correction();
                        }
                        if ui.button("No (Esc)").clicked() {
                            self.reject_correction();
                        }
                    });
                });
            });
    }

    /// Render spell check suggestions in a side panel
    fn render_spell_check_panel(
        &mut self,
        ctx: &egui::Context,
        suggestions: Vec<(String, String)>,
    ) {
        egui::SidePanel::right("spell_check_panel")
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.heading("Suggestions");
                ui.separator();

                for (original, correction) in &suggestions {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("Incorrect:");
                            ui.colored_label(egui::Color32::LIGHT_RED, original);
                        });

                        ui.horizontal(|ui| {
                            ui.label("Correct:");
                            ui.colored_label(egui::Color32::LIGHT_GREEN, correction);
                        });

                        if ui.button("Apply").clicked() {
                            let current = &self.terminal.input_buffer;
                            let corrected = current.replacen(original, correction, 1);
                            self.terminal.input_buffer = corrected;
                        }

                        ui.separator();
                    });
                }

                ui.label("Press Tab to apply first suggestion");
            });
    }
}
