# System Setup

Set up Reverb and assign keyboard shortcuts to read and stop speech.

- [macOS with Hammerspoon](#macos-hammerspoon)
- [Linux with GNOME and Piper](#linux-ubuntu-gnome-on-wayland)

## macOS (Hammerspoon)

### 1. Install Reverb and check the voices

Download the macOS archive from [GitHub Releases](https://github.com/amarilz/reverb/releases).
Choose `reverb-macos-aarch64.tar.gz` for Apple Silicon or `reverb-macos-x86_64.tar.gz` for Intel. Install the binary in `~/.local/bin`.
The example assumes the Apple Silicon archive is in Downloads.

```bash
mkdir -p "$HOME/.local/bin"
tar -xzf "$HOME/Downloads/reverb-macos-aarch64.tar.gz" -C "$HOME/.local/bin" reverb
"$HOME/.local/bin/reverb" --version
"$HOME/.local/bin/reverb" --list-voices
"$HOME/.local/bin/reverb" --test --voice Alice --rate 620 --text "Ciao, questa è una prova."
"$HOME/.local/bin/reverb" --test --voice Samantha --rate 450
```

If either voice is missing, add it under **System Settings → Accessibility → Read & Speak** or substitute a voice listed by Reverb. The rates above are the values passed to macOS `say`. Lower them for slower playback.

### 2. Add the Hammerspoon shortcuts

Install the [Lua edition of Hammerspoon](https://www.hammerspoon.org/go/), open
it, and grant it access under **System Settings → Privacy & Security →
Accessibility** so it can copy the selection.

Choose **Open Config** in the Hammerspoon menu and add this snippet to
`~/.hammerspoon/init.lua`. If you installed Reverb somewhere else, set
`reverbPath` to its absolute path.

```lua
local reverbPath = os.getenv("HOME") .. "/.local/bin/reverb"

local function runReverb(args)
    hs.task.new(reverbPath, nil, args):start()
end

local function speakSelection(voice, rate)
    hs.eventtap.keyStroke({"cmd"}, "c")
    hs.timer.doAfter(0.15, function()
        runReverb({"--queue", "--skip-code", "--voice", voice, "--rate", rate})
    end)
end

hs.hotkey.bind({"cmd"}, "[", function()
    speakSelection("Alice", "620")
end)

hs.hotkey.bind({"cmd", "shift"}, "[", function()
    speakSelection("Samantha", "450")
end)

hs.hotkey.bind({"cmd"}, "]", function()
    runReverb({"--stop"})
end)
```

### 3. Reload and try the shortcuts

Save the file and choose **Reload Config** from the Hammerspoon menu. Select
some text in another app and use one of these shortcuts:

| Shortcut | Action |
| --- | --- |
| `⌘ [` | Read in Italian with Alice at rate 620 |
| `⌘ ⇧ [` | Read in English with Samantha at rate 450 |
| `⌘ ]` | Stop playback and clear the queue |

The first two shortcuts copy the selection to the clipboard. They pass voice
and rate directly to Reverb, so you can switch voices between queued items
without maintaining JSON files.

## Linux (Ubuntu, GNOME on Wayland)

Reverb speaks through Speech Dispatcher (`spd-say`). The steps below plug the
[Piper](https://github.com/OHF-Voice/piper1-gpl) neural voices `en_US-ryan-high` (English) and
`it_IT-serena-high` (Italian) into Speech Dispatcher. GNOME shortcuts start playback in either
language and stop it.

Tested on Ubuntu 24.04 with GNOME 46.

### 1. Install packages and Reverb

Download `reverb-linux-x86_64.tar.gz` from [GitHub Releases](https://github.com/amarilz/reverb/releases). On ARM64, use `reverb-linux-aarch64.tar.gz` and adjust the command below. Run the commands from the directory containing the archive.

```bash
sudo apt install speech-dispatcher speech-dispatcher-espeak-ng wl-clipboard alsa-utils pipx
mkdir -p "$HOME/.local/bin"
tar -xzf reverb-linux-x86_64.tar.gz -C "$HOME/.local/bin" reverb
"$HOME/.local/bin/reverb" --version
pipx install piper-tts
```

### 2. Download the voices

```bash
mkdir -p ~/.local/share/piper-voices
~/.local/share/pipx/venvs/piper-tts/bin/python -m piper.download_voices \
    --data-dir ~/.local/share/piper-voices en_US-ryan-high it_IT-serena-high
```

Each voice needs both the `.onnx` model and its `.onnx.json` file. Other voices are listed in the
[voice samples](https://rhasspy.github.io/piper-samples/).

### 3. Register Piper in Speech Dispatcher

A user configuration replaces the system one, so start from a copy:

```bash
mkdir -p ~/.config/speech-dispatcher/modules
cp /etc/speech-dispatcher/speechd.conf ~/.config/speech-dispatcher/
cat >> ~/.config/speech-dispatcher/speechd.conf <<'EOF'

AddModule "piper" "sd_generic" "piper-generic.conf"
AddModule "espeak-ng" "sd_espeak-ng" "espeak-ng.conf"
DefaultModule piper
LanguageDefaultModule "en" "piper"
DefaultVoiceType "MALE1"
DefaultLanguage "en"
EOF
```

Create the Piper module (`@HOME@` becomes your home directory, `@DEL@` the unused DEL character):

```bash
sed -e "s|@HOME@|$HOME|g" -e "s|@DEL@|$(printf '\177')|" > ~/.config/speech-dispatcher/modules/piper-generic.conf <<'EOF'
# $RATE is 35..165 (SSIP rate +100..-100); Piper gets --length-scale $RATE/100.
GenericExecuteSynth \
"printf %s \'$DATA\' | @HOME@/.local/bin/piper -m @HOME@/.local/share/piper-voices/$VOICE.onnx --length-scale $(awk \'BEGIN{print $RATE/100}\') --output-raw 2>/dev/null | aplay -q -r 22050 -f S16_LE -t raw -c 1 -"

GenericCmdDependency "@HOME@/.local/bin/piper"
GenericLanguage "en" "en" "utf-8"

# Send the whole text to one Piper process, which streams sentence by sentence.
GenericMaxChunkLength 20000
GenericDelimiters "@DEL@"

GenericRateAdd 100
GenericRateMultiply -65
GenericRateForceInteger 1

AddVoice "en" "MALE1" "en_US-ryan-high"
AddVoice "it" "FEMALE1" "it_IT-serena-high"
DefaultVoice "en_US-ryan-high"
EOF
```

Restart Speech Dispatcher and test:

```bash
systemctl --user restart speech-dispatcher
spd-say -O                 # should list piper
"$HOME/.local/bin/reverb" --test --rate 50 --voice en_US-ryan-high
"$HOME/.local/bin/reverb" --test --rate 50 --voice it_IT-serena-high --text "Ciao, questa è una prova."
```

`--rate` ranges from `-100` to `100`: `0` is normal speed, `50` about 1.5x, `100` about 2.9x.
`--voice` takes a name from `spd-say -o piper -L`; without it, `DefaultVoice` is used. To add a
voice, download it and add an `AddVoice` line. An unknown voice name plays nothing.

### 4. Keyboard shortcuts

This wrapper copies the highlighted Wayland selection to the clipboard and then starts Reverb:

```bash
mkdir -p ~/.local/bin
cat > ~/.local/bin/reverb-selection <<'EOF'
#!/bin/sh
# Copy the highlighted text to the clipboard, then pass it to Reverb.
text=$(wl-paste --primary --no-newline --type text 2>/dev/null)
[ -n "$text" ] || exit 0
printf '%s' "$text" | wl-copy || exit 1
exec "$HOME/.local/bin/reverb" "$@"
EOF
chmod +x ~/.local/bin/reverb-selection
```

Bind Ctrl+[ to read in Italian, Ctrl+Shift+[ to read in English and Ctrl+] to stop:

```bash
B=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings
K=org.gnome.settings-daemon.plugins.media-keys.custom-keybinding
gsettings set org.gnome.settings-daemon.plugins.media-keys custom-keybindings \
    "['$B/reverb-start/', '$B/reverb-start-en/', '$B/reverb-stop/']"
gsettings set $K:$B/reverb-start/ name 'Reverb: speak selection (Italian)'
gsettings set $K:$B/reverb-start/ command "$HOME/.local/bin/reverb-selection --queue --skip-code --voice it_IT-serena-high --rate 50"
gsettings set $K:$B/reverb-start/ binding '<Control>bracketleft'
gsettings set $K:$B/reverb-start-en/ name 'Reverb: speak selection (English)'
gsettings set $K:$B/reverb-start-en/ command "$HOME/.local/bin/reverb-selection --queue --skip-code --voice en_US-ryan-high --rate 50"
gsettings set $K:$B/reverb-start-en/ binding '<Control><Shift>bracketleft'
gsettings set $K:$B/reverb-stop/ name 'Reverb: stop'
gsettings set $K:$B/reverb-stop/ command "$HOME/.local/bin/reverb --stop"
gsettings set $K:$B/reverb-stop/ binding '<Control>bracketright'
```

The first `gsettings set` replaces any existing custom shortcuts; add them to the list to keep them.
The shortcuts are global, so these key combinations no longer reach other applications.
