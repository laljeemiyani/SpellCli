#!/bin/bash
# SpellCli shell integration for Bash
# Add this to your ~/.bashrc: eval "$(spellcli --init bash)"

# Function to check command before execution
spellcli_preexec() {
    local cmd="$BASH_COMMAND"
    
    # Skip empty commands
    [ -z "$cmd" ] && return
    
    # Send command to spellcli for validation (if spellcli is available)
    if command -v spellcli &> /dev/null; then
        local corrected
        corrected=$(spellcli check "$cmd" --silent 2>/dev/null)
        
        if [ -n "$corrected" ] && [ "$corrected" != "$cmd" ]; then
            echo ""
            echo "💡 SpellCli suggestion: $corrected"
            echo "   (Press Ctrl+C to cancel, Enter to run original)"
        fi
    fi
}

# Register the preexec hook
if [ -n "$BASH_VERSION" ]; then
    trap 'spellcli_preexec' DEBUG
fi

# Voice input function (if microphone available)
spellcli_voice() {
    if command -v spellcli &> /dev/null; then
        echo "🎤 Listening..."
        local cmd
        cmd=$(spellcli voice --transcribe 2>/dev/null)
        
        if [ -n "$cmd" ]; then
            echo "📝 You said: $cmd"
            READLINE_LINE="$cmd"
            READLINE_POINT=${#cmd}
        fi
    fi
}

# Bind Ctrl+V to voice input (optional)
# bind -x '"\C-v": spellcli_voice'

echo "SpellCli Bash integration loaded"
