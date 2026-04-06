# SpellCli shell integration for PowerShell
# Add this to your $PROFILE: Invoke-Expression (& spellcli --init powershell | Out-String)

# Function to check command before execution
function SpellCli-PreExecution {
    param($Command)
    
    if (Get-Command spellcli -ErrorAction SilentlyContinue) {
        $corrected = & spellcli check $Command --silent 2>$null
        
        if ($corrected -and $corrected -ne $Command) {
            Write-Host ""
            Write-Host "💡 SpellCli suggestion: $corrected" -ForegroundColor Yellow
            Write-Host "   (Press Ctrl+C to cancel, Enter to run original)" -ForegroundColor DarkYellow
        }
    }
}

# Register prompt function
function global:prompt {
    $lastCommand = Get-History -Count 1
    
    if ($lastCommand) {
        SpellCli-PreExecution -Command $lastCommand.CommandLine
    }
    
    # Default PowerShell prompt
    "PS $($executionContext.SessionState.Path.CurrentLocation)> "
}

# Voice input function
function SpellCli-VoiceInput {
    if (Get-Command spellcli -ErrorAction SilentlyContinue) {
        Write-Host "🎤 Listening..." -ForegroundColor Cyan
        $cmd = & spellcli voice --transcribe 2>$null
        
        if ($cmd) {
            Write-Host "📝 You said: $cmd" -ForegroundColor Green
            # Insert into current prompt
            [System.Windows.Forms.SendKeys]::SendWait($cmd)
        }
    }
}

# Note: Ctrl+V binding requires PSReadLine
# Set-PSReadLineKeyHandler -Chord "Ctrl+v" -ScriptBlock { SpellCli-VoiceInput }

Write-Host "SpellCli PowerShell integration loaded"
