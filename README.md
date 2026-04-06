# SpellCli 🎤✨

**A custom terminal emulator with Grammarly-style real-time spell checking and Wispr Flow-style voice input.**

SpellCli brings the seamless spell-checking experience of Grammarly to your terminal, with voice input that works like Wispr Flow — all while maintaining full compatibility with Qwen Code, Claude Code, Gemini CLI, and all your favorite CLI tools.

---

## ✨ Features

### 📝 Real-Time Spell Checking (Grammarly-Style)
- **Instant feedback** — Red underlines appear as you type
- **Click-to-accept** — Tab to accept suggestions, Esc to ignore
- **Auto-correct mode** — Toggle for automatic corrections
- **Smart ignore** — URLs, file paths, flags, and tech terms are automatically excluded
- **Custom dictionaries** — Add your own words and project-specific terms

### 🎤 Voice Input (Wispr Flow-Style)
- **Floating microphone button** — Click and speak, no commands needed
- **Real-time transcription** — Text appears at your cursor as you speak
- **Local or Cloud** — Choose between local Whisper (privacy) or OpenAI API (accuracy)
- **Technical vocabulary** — Optimized for CLI commands (npm, git, docker, kubectl)

### 🔧 Command Autocorrection (thefuck-Style)
- **Smart fixes** — Automatically suggests corrections for failed commands
- **Rule-based engine** — Built-in rules for git, npm, docker, sudo, and more
- **Custom rules** — Create your own correction rules in YAML

### 🤖 Full AI CLI Compatibility
- **Works with Qwen Code, Claude Code, Gemini CLI** — Spell checks prompts as you type them
- **No interference** — Runs as a terminal emulator, not a shell hook
- **Enhanced productivity** — Better prompts = better AI responses

---

## 🚀 Quick Start

### Installation

**Prerequisites:**
- Rust 1.75+ (for building from source)
- Optional: OpenAI API key (for cloud voice mode)

**Build from source:**
```bash
git clone https://github.com/spellcli/spellcli.git
cd spellcli
cargo build --release
```

**Run:**
```bash
cargo run --release
```

### First Run

1. **Open SpellCli Terminal** — The app launches with a terminal interface
2. **Start typing** — Spell check works immediately as you type
3. **See suggestions** — Red underlines appear for misspelled words
4. **Accept corrections** — Press `Tab` to accept, `Esc` to ignore
5. **Use voice input** — Click the 🎤 button in the bottom-right corner

---

## 📖 How It Works

### Architecture

SpellCli is a **custom terminal emulator** (like Warp or Alacritty) built in Rust. This gives it full control over:

```
┌─────────────────────────────────────┐
│        SpellCli Terminal             │
│  ┌───────────────────────────────┐  │
│  │  Input Interceptor            │  │
│  │  (Captures keystrokes)        │  │
│  └──────────┬────────────────────┘  │
│             │                        │
│  ┌──────────▼────────────────────┐  │
│  │  Spell Check Engine           │  │
│  │  (Real-time validation)       │  │
│  └──────────┬────────────────────┘  │
│             │                        │
│  ┌──────────▼────────────────────┐  │
│  │  PTY (Pseudo-Terminal)        │  │
│  │  ┌─────────────────────────┐  │  │
│  │  │  bash/zsh/powershell    │  │  │
│  │  │  qwen code              │  │  │
│  │  │  claude code            │  │  │
│  │  │  npm, git, docker       │  │  │
│  │  └─────────────────────────┘  │  │
│  └───────────────────────────────┘  │
└─────────────────────────────────────┘
```

### Why a Custom Terminal?

**Critical insight:** AI CLI tools like Qwen Code and Claude Code run as **child processes** inside a PTY. They have their own input handling that bypasses shell hooks. This means:

- ❌ Shell hooks alone can't intercept AI tool prompts
- ❌ Windows CMD has zero extensibility
- ✅ Custom terminal = full control over all input

---

## ⚙️ Configuration

Create `~/.config/spellcli/spellclirc.yaml`:

```yaml
spellcheck:
  enabled: true
  language: en-US
  mode: suggestion  # suggestion | autocorrect
  dictionaries:
    - tech-terms
    - frameworks
  confidenceThreshold: 0.75

voice:
  enabled: true
  provider: local  # local | openai
  whisper:
    model: base  # tiny | base | small | medium
  openai:
    apiKey: ${OPENAI_API_KEY}
    model: whisper-1

correction:
  enabled: true
  requireConfirmation: true

ui:
  theme: dark
  fontSize: 14
  fontFamily: "JetBrains Mono"
```

---

## 🎯 User Flows

### Spell Check Flow

```
User types: "npm isntall express"
                    ^^^^^^
                    red underline

User presses Tab → accepts "install"
Text becomes: "npm install express"
Command executes ✅
```

### Voice Input Flow

```
1. User clicks 🎤 button (bottom-right corner)
2. Button pulses red: "Listening..."
3. User speaks: "npm install express and cors"
4. Text appears at cursor
5. User presses Enter to execute
```

### Command Correction Flow

```
User types: "git brnch"
Command fails: "git: 'brnch' is not a git command"

SpellCli suggests: "💡 Did you mean: git branch?"
User presses Enter → executes "git branch" ✅
```

---

## 📂 Project Structure

```
spellcli/
├── Cargo.toml                    # Rust dependencies
├── src/
│   ├── main.rs                   # Entry point
│   ├── app.rs                    # Main application loop
│   ├── terminal/                 # Terminal emulation
│   │   ├── pty.rs                # PTY management
│   │   ├── renderer.rs           # GPU rendering
│   │   └── grid.rs               # Terminal grid
│   ├── input/                    # Input interception
│   │   ├── interceptor.rs        # Keystroke capture
│   │   └── keyboard.rs           # Keyboard handling
│   ├── spellcheck/               # Spell checking
│   │   ├── engine.rs             # Core engine
│   │   ├── dictionary.rs         # Dictionary manager
│   │   └── suggester.rs          # Suggestions
│   ├── voice/                    # Voice input
│   │   ├── button.rs             # Floating 🎤 button
│   │   ├── transcriber.rs        # Whisper client
│   │   └── local.rs              # Local Whisper
│   ├── correction/               # Command correction
│   │   ├── engine.rs             # Correction engine
│   │   └── rules/                # Correction rules
│   ├── ui/                       # UI components
│   │   ├── overlay.rs            # Spell check overlay
│   │   └── popup.rs              # Suggestion popup
│   └── config/                   # Configuration
│       ├── schema.rs             # Config structure
│       └── loader.rs             # Config loader
├── shell-integration/            # Fallback for default terminals
│   ├── bash.sh
│   ├── zsh.sh
│   ├── fish.fish
│   └── powershell.ps1
├── dictionaries/                 # Spell check dictionaries
└── docs/                         # Documentation
```

---

## 🛠️ Development

### Build

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run
cargo run
```

### Test

```bash
# Run tests
cargo test

# Run with output
cargo test -- --nocapture
```

### Lint

```bash
cargo clippy
cargo fmt
```

---

## 📋 Roadmap

### Phase 1: Core Terminal ✅
- [x] Rust project scaffolding
- [x] PTY management
- [x] GPU rendering setup
- [x] Input interception

### Phase 2: Spell Check Engine ✅
- [x] Dictionary loading
- [x] Real-time spell checking
- [x] Suggestion system
- [x] Ignore patterns

### Phase 3: Voice Input ✅
- [x] Floating 🎤 button
- [x] Audio capture
- [x] Whisper integration (local + cloud)
- [x] Post-processing

### Phase 4: Command Correction (In Progress)
- [ ] Rule engine
- [ ] Built-in rules
- [ ] Shell history parser

### Phase 5: Polish & Production
- [ ] Theme system
- [ ] Performance optimization
- [ ] Installer packages
- [ ] Documentation

---

## 🤝 Contributing

Contributions are welcome! Please read our [Contributing Guide](docs/CONTRIBUTING.md) for details.

### Development Setup

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- **Warp Terminal** — Custom terminal architecture inspiration
- **Alacritty** — GPU-accelerated terminal rendering
- **Grammarly** — Real-time spell check UX
- **Wispr Flow** — Floating voice dictation button
- **thefuck** — Command correction rules
- **Qwen Code / Claude Code** — AI CLI tools

---

## 📞 Support

- **Documentation**: See `docs/` directory
- **Issues**: [GitHub Issues](https://github.com/spellcli/spellcli/issues)
- **Discussions**: [GitHub Discussions](https://github.com/spellcli/spellcli/discussions)

---

**Built with ❤️ using Rust**
