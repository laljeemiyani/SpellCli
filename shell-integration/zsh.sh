#!/bin/zsh
# SpellCli shell integration for Zsh
# Add this to your ~/.zshrc: eval "$(spellcli --init zsh)"

# ZSH provides the best real-time input monitoring via zle-line-pre-redraw

# Spell check on each prompt redraw
spellcli_zle_pre_redraw() {
    local buffer="$BUFFER"
    
    # Skip empty buffer
    [ -z "$buffer" ] && return
    
    # Check spelling (if spellcli is available)
    if command -v spellcli &> /dev/null; then
        local corrected
        corrected=$(spellcli check "$buffer" --silent --json 2>/dev/null)
        
        if [ -n "$corrected" ] && [ "$corrected" != "$buffer" ]; then
            # Show inline suggestion (limited UX compared to custom terminal)
            zle -M "💡 $corrected"
        fi
    fi
    
    zle reset-prompt
}

# Register the ZLE widget
zle -N zle-line-pre-redraw spellcli_zle_pre_redraw

# Voice input function
spellcli_voice() {
    if command -v spellcli &> /dev/null; then
        echo "🎤 Listening..."
        local cmd
        cmd=$(spellcli voice --transcribe 2>/dev/null)
        
        if [ -n "$cmd" ]; then
            echo "📝 You said: $cmd"
            BUFFER="$cmd"
            CURSOR=${#BUFFER}
            zle reset-prompt
        fi
    fi
}

# Register voice input as ZLE widget
zle -N spellcli_voice

# Bind Ctrl+V to voice input
bindkey '^V' spellcli_voice

echo "SpellCli Zsh integration loaded (best UX with Zsh!)"
