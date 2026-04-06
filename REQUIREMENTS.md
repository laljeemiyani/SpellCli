# SpellCli - Project Requirements & Architecture Document

## 1. Project Overview

**SpellCli** is a **custom terminal emulator** with built-in **Grammarly-style real-time spell checking** and **Wispr Flow-style voice input**. It provides:

1. **Real-Time Spell Checking** — As you type, errors are underlined in red with click-to-accept corrections (like Grammarly)
2. **Voice Input** — Floating 🎤 button for speech-to-text (like Wispr Flow, better than `/voice` commands)
3. **Command Autocorrection** — Smart fixes for mistyped commands (like `thefuck`)
4. **Full AI CLI Compatibility** — Works seamlessly with Qwen Code, Claude Code, Gemini CLI, and all standard terminal tools

### Target Users
- Developers using AI-assisted coding tools (Qwen Code, Claude Code, GitHub Copilot CLI)
- DevOps engineers who frequently type complex terminal commands
- Users who prefer voice input for accessibility or productivity
- Anyone who wants Grammarly-like spell checking in their terminal

### Why a Custom Terminal?

**Critical Insight:** Qwen Code, Claude Code, and similar AI CLIs run as **child processes** inside a PTY (pseudo-terminal). They have their own input handling that bypasses shell hooks. This means:

- ❌ **Shell hooks alone won't work** — AI tools read raw keyboard input, not shell commands
- ❌ **CMD has zero extensibility** — Windows CMD cannot be extended with real-time input monitoring
- ✅ **Custom terminal = full control** — Intercept keystrokes before they reach any child process (shell or AI tool)

---

## 2. Core Features

### 2.1 Real-Time Spell Check (Grammarly-Style)

#### User Experience
```
User types: "npm isntall express --sve"
                    ^^^^^^          ^^^
                    red underline   red underline

Hover/Tab: "isntall" → "install" (95% confidence)
           "--sve" → "--save" (90% confidence)

User presses Tab → accepts suggestion → text becomes "npm install express --save"
```

#### Features
- **Real-time validation** as each keystroke is typed (< 100ms latency)
- **Red underlines** for misspelled words (Grammarly-style)
- **Suggestion popup** on hover or Tab key
- **Two modes** (toggle):
  - **Suggestion Mode** (default): User accepts/rejects each correction
  - **Auto-Correct Mode**: Errors fixed automatically as user types
- **Custom dictionary support** — tech jargon, project-specific terms, abbreviations
- **Multi-language dictionaries** — US/UK English default, extensible
- **Smart ignore patterns** — URLs, file paths, code snippets, flags, variables

### 2.2 Voice Input (Wispr Flow-Style)

#### User Experience
```
┌─────────────────────────────────────────────────┐
│  user@machine:~/project $ npm install [🎤]      │  ← Floating mic button
│                                                 │
│  User clicks 🎤 → button pulses red             │
│  User speaks: "express and cors middleware"     │
│  Text appears at cursor position                │
│  user@machine:~/project $ npm install express   │
│  and cors middleware[🎤]                        │
└─────────────────────────────────────────────────┘
```

#### Features
- **Floating 🎤 button** in terminal corner (always visible, non-intrusive)
- **Click to start** — no wake word, no `/voice` command
- **Real-time transcription** — text appears at cursor as you speak
- **Click again to stop** — or auto-stop on pause
- **Technical vocabulary** — trained for CLI commands (npm, git, docker, kubectl)
- **Two modes**:
  - **Local Whisper** — offline, fast, privacy-first (tiny/base model)
  - **Cloud Whisper** — higher accuracy via OpenAI API (optional)
- **Language support** — English default, multi-language extensible

### 2.3 Command Suggestion & Autocorrection

#### Features
- **Learn from shell history** to suggest corrections
- **Rule-based correction engine** (inspired by `thefuck`)
- **Common patterns**:
  - Missing `sudo` on permission denied
  - Typos in commands (`pthon` → `python`)
  - Wrong flags (`git cmmit` → `git commit`)
  - Missing subcommands (`git push` → `git push --set-upstream origin main`)
- **Confidence scoring** — only auto-suggest when confidence is high
- **User feedback loop** — learn from accepted/rejected suggestions

### 2.4 AI Prompt Assistance

- **Pre-flight spell check** before sending prompts to AI tools
- **Grammar & clarity suggestions** for better prompt quality
- **Works inside Qwen Code, Claude Code, Gemini CLI** — spell checks prompts as you type them

---

## 3. System Architecture

```
┌──────────────────────────────────────────────────────────────────┐
│                        SpellCli Terminal                          │
│                                                                   │
│  ┌────────────────────────────────────────────────────────────┐   │
│  │                   UI Layer (Egui/WGPU)                      │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │   │
│  │  │  Terminal    │  │  Spell       │  │  Floating 🎤     │  │   │
│  │  │  Renderer    │  │  Overlay     │  │  Voice Button    │  │   │
│  │  │  (Grid)      │  │  (Underlines)│  │  (Transcription) │  │   │
│  │  └──────┬───────┘  └──────┬───────┘  └────────┬─────────┘  │   │
│  └─────────┼─────────────────┼───────────────────┼────────────┘   │
│            │                 │                   │                 │
│  ┌─────────┼─────────────────┼───────────────────┼────────────┐   │
│  │         ▼                 ▼                   ▼            │   │
│  │                    Input Interceptor                         │   │
│  │         Captures keystrokes BEFORE they reach PTY           │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │   │
│  │  │  Spell       │  │  Voice       │  │  Command         │  │   │
│  │  │  Checker     │  │  Input       │  │  Corrector       │  │   │
│  │  └──────┬───────┘  └──────┬───────┘  └────────┬─────────┘  │   │
│  └─────────┼─────────────────┼───────────────────┼────────────┘   │
│            │                 │                   │                 │
│  ┌─────────┼─────────────────┼───────────────────┼────────────┐   │
│  │         ▼                 ▼                   ▼            │   │
│  │                     Core Engines                            │   │
│  │  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │   │
│  │  │  Dictionary   │  │  Rule        │  │  Whisper         │  │   │
│  │  │  Manager      │  │  Engine      │  │  Client          │  │   │
│  │  └──────────────┘  └──────────────┘  └──────────────────┘  │   │
│  └────────────────────────────────────────────────────────────┘   │
│                              │                                     │
│                     PTY (Pseudo-Terminal)                         │
│                              │                                     │
│  ┌────────────────────────────────────────────────────────────┐   │
│  │              Child Processes (Any CLI Tool)                 │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐   │   │
│  │  │  bash/   │  │  qwen    │  │  claude  │  │  npm,    │   │   │
│  │  │  zsh/ps1 │  │  code    │  │  code    │  │  git     │   │   │
│  │  └──────────┘  └──────────┘  └──────────┘  └──────────┘   │   │
│  └────────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

---

## 4. Technology Stack

### 4.1 Core Runtime
- **Rust** — Primary language (proven by Warp, Alacritty, Zed)
- **Cargo** — Package manager and build system

### 4.2 Terminal Emulation
- **`alacritty_terminal`** or **`portable-pty`** — PTY management and terminal state
- **`wgpu`** — GPU-accelerated rendering
- **`egui`** — Immediate mode GUI (for floating 🎤 button, suggestion popups)

### 4.3 Spell Checking
- **`hunspell-rs`** or **`symspell`** — Core spell checking engine
- **Hunspell dictionaries** — Multi-language support (.aff/.dic files)
- **Custom word lists** — User-defined dictionaries (.txt)

### 4.4 Voice Input
- **`cpal`** — Cross-platform audio capture (microphone)
- **`whisper-rs`** — Rust bindings for Whisper.cpp (local mode)
- **`reqwest`** — HTTP client for OpenAI Whisper API (cloud mode)
- **`rodio`** — Audio playback (for confirmation sounds)

### 4.5 Command Correction
- **Custom rule engine** — Inspired by `thefuck` architecture
- **Shell history parser** — `.bash_history`, `.zsh_history, PowerShell history`
- **Fuzzy matching** — `fuzzy-matcher` crate for command similarity

### 4.6 Configuration
- **`serde` + `serde_yaml`** — Config file parsing (`.spellclirc.yaml`)
- **`directories`** — Cross-platform config/data directory paths

### 4.7 String Processing
- **`unicode-segmentation`** — Proper text segmentation
- **`levenshtein`** — String distance for suggestions
- **`regex`** — Ignore patterns (URLs, paths, code)

### 4.8 Cross-Platform
- **`cfg` attributes** — OS-specific code paths
- **`tauri`** (optional) — If web-based overlay preferred over egui

---

## 5. Detailed Feature Specifications

### 5.1 Spell Check Engine

#### 5.1.1 Input Processing Flow
```
Keystroke captured by Input Interceptor
         ↓
Buffer updated: "npm isntall"
         ↓
Tokenize on word boundaries: ["npm", "isntall"]
         ↓
Check each token against dictionary:
  - "npm" → ✓ (in tech-terms dict)
  - "isntall" → ✗ (not found)
         ↓
Find closest match using Levenshtein distance:
  - "isntall" → "install" (distance: 1, confidence: 0.95)
         ↓
Render red underline beneath "isntall" in terminal
         ↓
On Tab/Hover: Show suggestion popup "install?"
         ↓
User accepts → Replace "isntall" with "install" in buffer
         ↓
Forward corrected buffer to PTY
```

#### 5.1.2 Dictionary Structure
```
spellcli/dictionaries/
├── en-US.dic          # US English dictionary (Hunspell format)
├── en-US.aff          # US English affix rules
├── en-UK.dic          # British English
├── en-UK.aff
├── tech-terms.txt     # npm, git, docker, kubectl, express, react, etc.
├── frameworks.txt     # fastapi, nextjs, tailwind, etc.
└── custom.txt         # User-defined terms (auto-populated)
```

#### 5.1.3 Smart Ignore Patterns
Automatically skip validation for:
- **URLs**: `https://example.com/path?query=1`
- **File paths**: `/usr/local/bin`, `./src/index.ts`, `C:\Users\file.txt`
- **Code blocks**: Backtick-wrapped text
- **Flags**: `--flag`, `-v`, `--long-option=value`
- **Environment variables**: `$HOME`, `${PATH}`, `%USERPROFILE%`
- **Package names**: `@scope/package`, `npm-package`
- **Hashes/IDs**: Git SHAs, UUIDs

Pattern detection via regex:
```rust
const IGNORE_PATTERNS: &[&str] = &[
    r"https?://\S+",           // URLs
    r"(/[^\s]+)|(\.[/\\]\S+)", // File paths
    r"--?\w+(-\w+)*",         // Flags
    r"\$\{?\w+\}?",            // Env vars
    r"`[^`]+`",                // Code blocks
];
```

#### 5.1.4 Configuration
```yaml
# ~/.config/spellcli/spellclirc.yaml
spellcheck:
  enabled: true
  language: en-US
  mode: suggestion  # suggestion | autocorrect
  dictionaries:
    - tech-terms
    - frameworks
    - ~/.spellcli/custom-dict.txt
  ignorePatterns:
    - urls
    - filePaths
    - flags
    - envVars
  confidenceThreshold: 0.75
  maxSuggestions: 3

voice:
  enabled: true
  hotkey: null  # Click-based, no hotkey by default
  provider: local  # local | openai
  whisper:
    model: base  # tiny | base | small | medium
    language: en
  openai:
    apiKey: ${OPENAI_API_KEY}
    model: whisper-1

correction:
  enabled: true
  requireConfirmation: true
  rules:
    include: all
    exclude: []
  priority:
    sudo: 100
    git: 200

ui:
  theme: dark  # dark | light | auto
  fontSize: 14
  fontFamily: "JetBrains Mono"
  underlineColor: "#FF4444"
  suggestionPopup:
    position: below  # below | above
    autoShow: true

logging:
  level: warn  # debug | info | warn | error
  file: ~/.local/share/spellcli/spellcli.log
```

### 5.2 Voice Input Engine

#### 5.2.1 User Flow
```
1. User sees floating 🎤 button (bottom-right corner of terminal)
2. User clicks 🎤 → button pulses red, shows "Listening..."
3. User speaks command naturally
4. Audio captured via cpal, streamed to Whisper
5. Transcription returned in real-time
6. Text inserted at current cursor position in terminal
7. User reviews, continues typing or presses Enter
8. Click 🎤 again to stop (or auto-stop on 2s pause)
```

#### 5.2.2 Floating Button Design
```
┌─────────────────────────────────────────────────┐
│  user@machine:~/project $                       │
│                                                 │
│                                                 │
│                                    ┌─────┐      │
│                                    │ 🎤  │      │  ← Always visible
│                                    └─────┘         │
└─────────────────────────────────────────────────┘

When active:
                                    ┌─────┐
                                    │ 🔴  │      │  ← Pulsing red
                                    └─────┘
                                    "Listening..."
```

#### 5.2.3 Whisper Integration
```rust
enum VoiceProvider {
    Local {
        model: WhisperModel,  // tiny, base, small, medium
        language: String,
    },
    OpenAI {
        api_key: String,
        model: String,  // "whisper-1"
    },
}

enum WhisperModel {
    Tiny,   // ~39MB, fastest, lowest accuracy
    Base,   // ~74MB, good balance
    Small,  // ~244MB, higher accuracy
    Medium, // ~769MB, best local accuracy
}
```

#### 5.2.4 Technical Vocabulary Enhancement
- **Custom prompt prefix** for Whisper: "This is a terminal command. Transcribe technical terms accurately: npm, git, docker, kubectl, express, react..."
- **Post-processing dictionary**: Map common misrecognitions
  ```rust
  const COMMON_FIXES: &[(&str, &str)] = &[
      ("in pm", "npm"),
      ("get hub", "GitHub"),
      ("docker compose", "docker compose"),
      ("cue file", "kubectl"),
  ];
  ```
- **Context-aware learning**: Track user's frequent commands, boost their recognition priority

### 5.3 Command Correction Engine

#### 5.3.1 Rule Structure
```rust
trait CorrectionRule {
    fn name(&self) -> &str;
    fn priority(&self) -> u32;  // Lower = higher priority
    fn enabled_by_default(&self) -> bool;
    
    fn matches(&self, command: &Command) -> bool;
    fn get_correction(&self, command: &Command) -> Option<String>;
    fn side_effect(&self, _old: &Command, _new: &str) {}
}

struct Command {
    script: String,       // Full command string
    output: String,       // Command output (if executed)
    exit_code: Option<i32>, // Exit status
}
```

#### 5.3.2 Built-in Rules
| Rule Name | Trigger | Correction |
|-----------|---------|------------|
| `sudo` | "permission denied" in output | Prepend `sudo` |
| `no_command` | "command not found" + similar exists | Suggest correct command |
| `git_push` | git push without upstream | Add `--set-upstream origin <branch>` |
| `git_not_command` | `git brnch`, `git cmmit` | Fix git subcommand typos |
| `npm_typo` | `npm isntall`, `npm unistall` | Fix npm command typos |
| `cd_correction` | `cd` to non-existent path | Spell-check directory name |
| `docker_typo` | `docker rmi` typos, wrong flags | Fix docker commands |
| `missing_flag` | Common missing flags patterns | Suggest required flags |

#### 5.3.3 Custom Rules
Users create rules in `~/.config/spellcli/rules/`:
```yaml
# ~/.config/spellcli/rules/my-rule.yaml
name: my_custom_rule
priority: 100
match:
  contains: "wrong-command"
correction:
  replace:
    from: "wrong-command"
    to: "correct-command"
```

### 5.4 Shell Integration (Fallback for Default Terminals)

For users who prefer their default terminal, provide **limited but functional** shell hooks:

#### 5.4.1 Installation
```bash
# Bash - Add to ~/.bashrc
eval "$(spellcli --init bash)"

# Zsh - Add to ~/.zshrc
eval "$(spellcli --init zsh)"

# Fish - Add to ~/.config/fish/config.fish
spellcli --init fish | source

# PowerShell - Add to $PROFILE
Invoke-Expression (& spellcli --init powershell | Out-String)
```

#### 5.4.2 Capabilities (Limited vs Custom Terminal)
| Feature | Custom Terminal | Default Terminal (Shell Hooks) |
|---------|----------------|-------------------------------|
| Real-time spell check | ✅ Full (keystroke-level) | ⚠️ Limited (on Enter only for bash, better for zsh) |
| Red underlines | ✅ Yes | ❌ No (terminal limitation) |
| Voice input | ✅ Floating button | ⚠️ Separate command only |
| AI tool prompts | ✅ Full support | ❌ Not supported |
| Command correction | ✅ Real-time | ✅ Works (on failed commands) |

#### 5.4.3 ZSH Best Experience
ZSH gets the **best default-terminal UX** via `zle-line-pre-redraw`:
```zsh
# ZSH hook - fires before each prompt redraw
spellcli_zle_pre_redraw() {
    local buffer="$BUFFER"
    local corrected=$(spellcli check "$buffer" --silent --json)
    if [ "$corrected" != "$buffer" ]; then
        # Show suggestion inline (limited UX)
        echo -ne "\r💡 $corrected"
    fi
    zle reset-prompt
}
zle -N zle-line-pre-redraw spellcli_zle_pre_redraw
```

---

## 6. User Flows

### 6.1 Spell Check Flow (Custom Terminal)
```
User opens SpellCli Terminal
         ↓
Types: "npm isntall express"
         ↓
Input Interceptor captures each keystroke
         ↓
Spell Check Engine validates in real-time (< 100ms)
         ↓
Finds: "isntall" → "install" (confidence: 0.95)
         ↓
Renders red underline beneath "isntall"
         ↓
User hovers or presses Tab
         ↓
Suggestion popup: "install?"
         ↓
User options:
  - Tab → Accept suggestion → "npm install express"
  - Esc → Ignore and continue
  - Space → See more suggestions
  - Toggle auto-correct mode → future errors fixed automatically
         ↓
Corrected command sent to PTY → executes
```

### 6.2 Voice Input Flow
```
User sees floating 🎤 button (bottom-right)
         ↓
User clicks 🎤
         ↓
Button pulses red, shows "Listening..."
         ↓
User speaks: "npm install express and cors middleware"
         ↓
Audio captured via cpal → sent to Whisper
         ↓
Transcription returned (< 2s local, < 1s cloud)
         ↓
Text inserted at cursor position in terminal
         ↓
User reviews, presses Enter
         ↓
Command executes
```

### 6.3 Command Correction Flow
```
User types: "git brnch" (typo not caught by spell check)
         ↓
Command executes, fails: "git: 'brnch' is not a git command"
         ↓
SpellCli detects failed command + analyzes output
         ↓
Matches rule: git_not_command
         ↓
Shows: "💡 Did you mean: git branch? [Enter] Yes  [Esc] No"
         ↓
User presses Enter → executes "git branch"
```

### 6.4 AI Prompt Spell Check Flow (Inside Qwen Code)
```
User runs: qwen code
         ↓
Qwen prompts: "What would you like to build?"
         ↓
User types: "crete a react compnent with useEfect"
         ↓
SpellCli intercepts keystrokes (before Qwen sees them)
         ↓
Real-time spell check:
  - "crete" → "create" (red underline)
  - "compnent" → "component" (red underline)
  - "useEfect" → "useEffect" (red underline)
         ↓
User accepts all suggestions (Tab)
         ↓
Corrected prompt: "create a react component with useEffect"
         ↓
Qwen receives corrected prompt → generates better response
```

---

## 7. Project Structure

```
spellcli/
├── Cargo.toml                        # Rust project manifest
├── Cargo.lock                        # Dependency lock file
├── README.md                         # Project overview
├── CHANGELOG.md                      # Version history
├── LICENSE                           # License file
│
├── src/
│   ├── main.rs                       # Application entry point
│   ├── app.rs                        # Main application state & loop
│   │
│   ├── terminal/
│   │   ├── mod.rs                    # Terminal module
│   │   ├── pty.rs                    # PTY management
│   │   ├── renderer.rs               # GPU terminal rendering (wgpu)
│   │   ├── grid.rs                   # Terminal grid data structure
│   │   └── shell.rs                  # Shell detection & setup
│   │
│   ├── input/
│   │   ├── mod.rs                    # Input module
│   │   ├── interceptor.rs            # Keystroke interception layer
│   │   ├── keyboard.rs               # Keyboard event handling
│   │   └── mouse.rs                  # Mouse event handling
│   │
│   ├── spellcheck/
│   │   ├── mod.rs                    # Spell check module
│   │   ├── engine.rs                 # Core spell checking logic
│   │   ├── dictionary.rs             # Dictionary loading & merging
│   │   ├── tokenizer.rs              # Text tokenization
│   │   ├── suggester.rs              # Suggestion ranking
│   │   └── patterns.rs               # Ignore pattern matching
│   │
│   ├── voice/
│   │   ├── mod.rs                    # Voice module
│   │   ├── button.rs                 # Floating 🎤 button (egui)
│   │   ├── capture.rs                # Audio capture (cpal)
│   │   ├── transcriber.rs            # Whisper client
│   │   ├── local.rs                  # Local Whisper (whisper-rs)
│   │   ├── cloud.rs                  # OpenAI Whisper API
│   │   └── postprocess.rs            # Transcription cleanup
│   │
│   ├── correction/
│   │   ├── mod.rs                    # Command correction module
│   │   ├── engine.rs                 # Rule matching engine
│   │   ├── rules/
│   │   │   ├── mod.rs                # Rule registry
│   │   │   ├── sudo.rs               # Missing sudo rule
│   │   │   ├── no_command.rs         # Command typo rule
│   │   │   ├── git.rs                # Git command rules
│   │   │   ├── npm.rs                # NPM command rules
│   │   │   ├── docker.rs             # Docker command rules
│   │   │   └── cd.rs                 # CD correction rule
│   │   └── history.rs                # Shell history parser
│   │
│   ├── ui/
│   │   ├── mod.rs                    # UI module
│   │   ├── overlay.rs                # Spell check overlay (egui)
│   │   ├── popup.rs                  # Suggestion popup
│   │   ├── theme.rs                  # Theme management
│   │   └── icons.rs                  # Icon rendering
│   │
│   ├── config/
│   │   ├── mod.rs                    # Config module
│   │   ├── loader.rs                 # Config file discovery
│   │   ├── schema.rs                 # Config structure (serde)
│   │   └── defaults.rs               # Default configuration
│   │
│   └── utils/
│       ├── mod.rs
│       ├── logger.rs                 # Logging setup
│       ├── fuzzy.rs                  # Fuzzy string matching
│       └── platform.rs               # OS-specific utilities
│
├── dictionaries/
│   ├── en-US.dic
│   ├── en-US.aff
│   ├── en-UK.dic
│   ├── en-UK.aff
│   ├── tech-terms.txt
│   └── frameworks.txt
│
├── shell-integration/
│   ├── bash.sh                       # Bash hook script
│   ├── zsh.sh                        # Zsh hook script (best UX)
│   ├── fish.fish                     # Fish hook script
│   └── powershell.ps1                # PowerShell hook script
│
├── rules/
│   └── default.yaml                  # Default correction rules
│
├── tests/
│   ├── unit/
│   │   ├── spellcheck_test.rs
│   │   ├── correction_test.rs
│   │   └── voice_test.rs
│   └── integration/
│       └── terminal_test.rs
│
├── docs/
│   ├── INSTALLATION.md
│   ├── CONFIGURATION.md
│   ├── VOICE-SETUP.md
│   ├── CUSTOM-RULES.md
│   └── MIGRATION.md                  # From default terminal
│
├── build/
│   ├── macos/Info.plist
│   ├── windows/installer.nsi
│   └── linux/spellcli.desktop
│
└── .github/
    └── workflows/
        ├── ci.yml                    # Continuous integration
        └── release.yml               # Automated releases
```

---

## 8. Command Reference

```bash
# SpellCli Terminal (standalone app - no CLI commands needed for main UX)

# Optional CLI commands for configuration & shell integration:

spellcli --init <shell>             # Generate shell integration script (fallback mode)
spellcli --install                  # Install shell integration to current shell config

spellcli config                     # Open config file in default editor
spellcli config set <key> <value>   # Set a config value
spellcli config get <key>           # Get a config value

spellcli dict add <word>            # Add word to custom dictionary
spellcli dict remove <word>         # Remove word from dictionary
spellcli dict list                  # List all custom words

spellcli rules list                 # List all available correction rules
spellcli rules enable <rule>        # Enable a rule
spellcli rules disable <rule>       # Disable a rule

spellcli voice --test               # Test microphone and voice setup
spellcli voice --transcribe <file>  # Transcribe audio file
spellcli voice --model <model>      # Switch Whisper model

spellcli --version                  # Show version
spellcli --help                     # Show help
```

---

## 9. Installation & Setup

### 9.1 Prerequisites
- **Rust 1.75+** (for building from source)
- **Pre-built binaries** available for macOS, Linux, Windows

### 9.2 Installation

#### macOS
```bash
# Homebrew (recommended)
brew install spellcli

# Or download from releases
open https://github.com/spellcli/spellcli/releases
```

#### Linux
```bash
# APT (Debian/Ubuntu)
curl -fsSL https://spellcli.dev/install.sh | sudo bash

# Or download AppImage/DEB from releases
```

#### Windows
```powershell
# Winget
winget install spellcli

# Or download installer from releases
```

### 9.3 First Run
```
1. Open SpellCli Terminal
2. First-run wizard:
   - Select language (default: en-US)
   - Choose voice provider (local/OpenAI)
   - If OpenAI: enter API key (optional)
   - Set as default terminal? (optional)
3. Start typing — spell check works immediately
4. Click 🎤 button to test voice input
```

### 9.4 Shell Integration (Optional Fallback)
```bash
# For users who want spell check in their default terminal too:
spellcli --install

# This adds hooks to your shell config (limited UX vs custom terminal)
```

---

## 10. Development Roadmap

### Phase 1: Core Terminal (Weeks 1-3)
- [ ] Rust project scaffolding
- [ ] PTY management (portable-pty)
- [ ] GPU-accelerated rendering (wgpu)
- [ ] Shell spawning (bash, zsh, powershell, cmd)
- [ ] Basic keyboard input handling
- [ ] Cross-platform build setup

### Phase 2: Spell Check Engine (Weeks 4-6)
- [ ] Input interception layer (keystroke-level)
- [ ] Dictionary loading system (Hunspell)
- [ ] Real-time spell checking (< 100ms)
- [ ] Red underline rendering
- [ ] Suggestion popup system
- [ ] Tab-to-accept, Esc-to-ignore
- [ ] Auto-correct mode toggle
- [ ] Custom dictionary support
- [ ] Ignore patterns (URLs, paths, flags)

### Phase 3: Voice Input (Weeks 7-9)
- [ ] Floating 🎤 button (egui overlay)
- [ ] Audio capture (cpal)
- [ ] Local Whisper integration (whisper-rs)
- [ ] Cloud Whisper integration (OpenAI API)
- [ ] Real-time transcription streaming
- [ ] Text insertion at cursor
- [ ] Technical vocabulary enhancement
- [ ] Post-processing dictionary

### Phase 4: Command Correction (Weeks 10-11)
- [ ] Rule engine architecture
- [ ] Built-in rules (sudo, git, npm, cd, docker)
- [ ] Shell history parser
- [ ] Failed command detection
- [ ] Interactive correction prompts
- [ ] Custom rule support (YAML)

### Phase 5: Polish & Production (Weeks 12-14)
- [ ] Theme system (dark, light, custom)
- [ ] Font configuration
- [ ] Performance optimization (< 100ms spell check, < 2s voice)
- [ ] Cross-platform testing (macOS, Linux, Windows)
- [ ] Shell integration scripts (fallback mode)
- [ ] Configuration UI
- [ ] Comprehensive documentation
- [ ] Installer packages (brew, apt, winget)
- [ ] CI/CD pipeline

### Phase 6: Advanced Features (Post-Launch)
- [ ] Multi-language spell check (Spanish, French, German, etc.)
- [ ] Grammar checking (beyond spelling)
- [ ] Command explanation (before executing)
- [ ] Security scanning (warn about dangerous commands)
- [ ] Team dictionaries (shared project terms)
- [ ] VS Code extension (integrated terminal spell check)
- [ ] Wake word detection ("Hey Spell")
- [ ] Voice command macros

---

## 11. Non-Functional Requirements

### 11.1 Performance
- **Spell check latency**: < 100ms per keystroke
- **Voice transcription latency**: < 2s (local), < 1s (cloud)
- **Terminal rendering**: 60 FPS
- **Memory usage**: < 200MB (without voice), < 500MB (with local Whisper)
- **Startup time**: < 1s

### 11.2 Compatibility
- **OS**: macOS 12+, Windows 10+, Linux (Ubuntu 20+, Fedora 35+, Arch)
- **Shells**: Bash 5+, Zsh 5.8+, Fish 3.3+, PowerShell 7+, CMD
- **AI Tools**: Qwen Code, Claude Code, Gemini CLI, Copilot CLI, Aider
- **Architectures**: x86_64, ARM64 (Apple Silicon, Windows ARM)

### 11.3 Security
- Never log or store sensitive data (API keys, passwords in commands)
- Sanitize all shell inputs to prevent injection
- Voice data processed locally by default (opt-in cloud)
- Clear microphone buffer after each session
- Secure API key storage (OS keychain)

### 11.4 Accessibility
- Voice input for users with mobility impair
- High-contrast terminal themes
- Screen reader compatible (where possible)
- Adjustable font sizes

### 11.5 Extensibility
- Plugin system for custom rules (future)
- Custom dictionary APIs (future)
- Theme marketplace (future)

---

## 12. Error Handling

### 12.1 Spell Check Errors
```
Input: "xyzabc123" (not in dictionary, no close match)
Output: Keep as-is (assume it's intentional, no underline)
```

### 12.2 Voice Input Errors
```
Error: Microphone not found
Output: "❌ No microphone detected. Please check your audio setup."

Error: Transcription failed
Output: "❌ Could not understand. Please try again or type manually."

Error: OpenAI API error
Output: "❌ Voice service error: <message>. Falling back to local mode."
```

### 12.3 Command Correction Errors
```
Error: No matching rule found
Output: "No suggestions available. Command may be correct."

Error: Rule execution failed
Output: "⚠️ Correction failed. Running original command."
```

### 12.4 Terminal Errors
```
Error: PTY failed to spawn
Output: "❌ Failed to start shell: <error>. Falling back to /bin/sh"

Error: GPU rendering failed
Output: "⚠️ GPU rendering unavailable, falling back to software rendering"
```

---

## 13. Testing Strategy

### 13.1 Unit Tests
- Spell checker with various inputs (typos, edge cases)
- Individual rule testing
- Dictionary loading and merging
- Tokenizer edge cases
- Ignore pattern matching

### 13.2 Integration Tests
- Full terminal input → spell check → PTY execution flow
- Voice input pipeline (mocked Whisper)
- Command correction → suggestion → execution flow

### 13.3 E2E Tests
- Real PTY sessions with test commands
- Voice input with test audio files
- Config file loading and precedence
- Cross-platform behavior consistency

### 13.4 Performance Tests
- Benchmark spell check latency per keystroke
- Memory usage profiling
- Voice transcription latency
- Terminal rendering FPS

### 13.5 Manual Testing
- Real-world usage with Qwen Code, Claude Code
- Voice input accuracy for technical commands
- User experience validation (Tab-to-accept, auto-correct mode)

---

## 14. Risks & Mitigations

| Risk | Impact | Likelihood | Mitigation |
|------|--------|------------|------------|
| PTY compatibility issues with AI tools | High | Medium | Test extensively with Qwen/Claude/Gemini, fallback to raw mode |
| Voice accuracy for technical terms | High | Medium | Custom vocabulary, post-processing, OpenAI fallback |
| Performance overhead on low-end machines | Medium | Low | Rust native performance, disable features toggle |
| Cross-platform rendering inconsistencies | Medium | Medium | Use proven libraries (wgpu, egui), test on all OS |
| False positive spell corrections | Low | Medium | Confidence thresholds, user confirmation, custom dicts |
| Privacy concerns with voice | High | Low | Local-first processing, transparent policies, no audio storage |
| User adoption (vs default terminal) | Medium | Medium | Seamless migration, clear value prop, free & open-source |

---

## 15. Success Metrics

- **Accuracy**: > 95% spell check accuracy on common typos
- **Speed**: < 100ms spell check, < 2s voice transcription
- **Adoption**: 1000+ GitHub stars in first 6 months
- **User satisfaction**: > 4.5/5 rating in surveys
- **Rule coverage**: 50+ built-in correction rules at launch
- **Voice accuracy**: > 90% accuracy for common CLI commands
- **Performance**: 60 FPS terminal rendering, < 200MB memory

---

## 16. Glossary

| Term | Definition |
|------|------------|
| **SpellCli** | The custom terminal with spell checking and voice input |
| **PTY** | Pseudo-Terminal — interface for terminal emulators to run shells |
| **Grammarly-Style** | Real-time spell check with underlines and click-to-accept |
| **Wispr Flow-Style** | Floating voice button for speech-to-text |
| **Input Interceptor** | Layer that captures keystrokes before PTY |
| **Whisper** | OpenAI's speech recognition model (local via whisper.cpp or cloud API) |
| **Rule** | A pattern-matching function that suggests command corrections |
| **Shell Integration** | Scripts that hook into bash/zsh/fish/PowerShell (fallback mode) |
| **TUI** | Terminal User Interface |
| **Confidence Score** | How certain the tool is about a suggestion (0-1) |
| **Egui** | Immediate mode GUI library for Rust |
| **WGPU** | WebGPU implementation for GPU rendering in Rust |

---

## 17. References & Inspiration

- **Warp Terminal** — Custom terminal architecture, command blocks
- **Alacritty** — GPU-accelerated terminal rendering (Rust + wgpu)
- **Grammarly** — Real-time spell check UX, suggestion flow
- **QuillBot** — Auto-correct mode, AI-powered writing assistance
- **Wispr Flow** — Floating voice dictation button UX
- **thefuck** — Command correction rule engine
- **Qwen Code / Claude Code** — AI CLI tools that run inside terminals
- **Zed Editor** — Rust-based, GPU-accelerated performance

---

*Document Version: 2.0*  
*Last Updated: 2026-04-05*  
*Author: SpellCli Team*
