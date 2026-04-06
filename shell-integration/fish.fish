# SpellCli shell integration for Fish
# Add this to your ~/.config/fish/config.fish: spellcli --init fish | source

# Function to check command before execution
function spellcli_preexec --on-event fish_preexec
    if command -v spellcli &> /dev/null
        set corrected (spellcli check $argv[1] --silent 2>/dev/null)
        
        if [ -n "$corrected" ] && [ "$corrected" != "$argv[1]" ]
            echo ""
            echo "💡 SpellCli suggestion: $corrected"
            echo "   (Press Ctrl+C to cancel, Enter to run original)"
        end
    end
end

# Voice input function
function spellcli_voice
    if command -v spellcli &> /dev/null
        echo "🎤 Listening..."
        set cmd (spellcli voice --transcribe 2>/dev/null)
        
        if [ -n "$cmd" ]
            echo "📝 You said: $cmd"
            commandline "$cmd"
            commandline -f repaint
        end
    end
end

# Bind Ctrl+V to voice input
bind \cv spellcli_voice

echo "SpellCli Fish integration loaded"
