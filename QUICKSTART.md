# SpellCli - Quick Start Guide

## 🚀 Getting Started in 5 Minutes

### Step 1: Build the Project

```bash
# Clone the repository
git clone https://github.com/spellcli/spellcli.git
cd spellcli

# Build (requires Rust 1.75+)
cargo build --release

# Or just run in development mode
cargo run
```

### Step 2: Launch SpellCli Terminal

```bash
# After building
./target/release/spellcli

# Or in development mode
cargo run
```

### Step 3: Try Spell Checking

1. **Start typing** in the terminal
2. Type: `npm isntall express`
3. You'll see a **red underline** beneath "isntall"
4. **Press Tab** to accept the suggestion → "install"
5. **Press Enter** to execute the corrected command

### Step 4: Try Voice Input

1. **Click the 🎤 button** in the bottom-right corner
2. The button will pulse red: "Listening..."
3. **Speak a command**: "npm install express"
4. **Text appears** at your cursor position
5. **Press Enter** to execute

### Step 5: Configure (Optional)

Create your config file:

```bash
# Linux/macOS
mkdir -p ~/.config/spellcli
nano ~/.config/spellcli/spellclirc.yaml

# Windows
notepad %USERPROFILE%\.config\spellcli\spellclirc.yaml
```

Add your settings:

```yaml
spellcheck:
  enabled: true
  language: en-US
  mode: suggestion  # or "autocorrect"

voice:
  enabled: true
  provider: local  # or "openai" for cloud mode
  openai:
    apiKey: sk-your-openai-key-here
```

---

## 🎯 Key Shortcuts

| Key | Action |
|-----|--------|
| `Tab` | Accept spell check suggestion |
| `Esc` | Ignore suggestion |
| `Space` | Show more suggestions |
| `Ctrl+V` | Voice input (if configured) |
| `🎤 button` | Click to start voice input |

---

## 📝 Example Usage

### With Qwen Code

```bash
# Start Qwen Code inside SpellCli
qwen code

# Qwen prompts: "What would you like to build?"
# You type: "crete a react compnent with useEfect"
# SpellCli underlines: "crete", "compnent", "useEfect"
# You press Tab (accepts all) → "create a react component with useEffect"
# Qwen receives corrected prompt → better response!
```

### With Voice Input

```bash
# Click 🎤 button
# Speak: "docker compose up -d"
# Text appears: "docker compose up -d"
# Press Enter → executes
```

### Command Correction

```bash
# You type: "git brnch"
# Command fails
# SpellCli suggests: "💡 Did you mean: git branch?"
# Press Enter → executes corrected command
```

---

## 🐛 Troubleshooting

### Voice Input Not Working?

1. **Check microphone permissions** - OS may prompt for access
2. **Test microphone** - Run `spellcli voice --test`
3. **Try cloud mode** - Set `provider: openai` in config with API key

### Spell Check Too Aggressive?

```yaml
# Increase confidence threshold
spellcheck:
  confidenceThreshold: 0.9  # Only show high-confidence suggestions
```

### Spell Check Not Catching Errors?

```yaml
# Add custom dictionary
spellcheck:
  dictionaries:
    - tech-terms
    - ~/my-custom-words.txt
```

---

## 📚 Next Steps

- Read [REQUIREMENTS.md](REQUIREMENTS.md) for full architecture
- Check [docs/CONFIGURATION.md](docs/CONFIGURATION.md) for all settings
- See [docs/VOICE-SETUP.md](docs/VOICE-SETUP.md) for voice configuration
- Join discussions on [GitHub](https://github.com/spellcli/spellcli/discussions)

---

**Happy typing! 🎉**
