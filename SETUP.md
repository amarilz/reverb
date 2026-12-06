# System Setup

How to prepare a machine for Reverb after cloning the repository.

## Linux (Ubuntu, GNOME on Wayland)

Reverb speaks through Speech Dispatcher (`spd-say`). The steps below plug the
[Piper](https://github.com/OHF-Voice/piper1-gpl) neural voices `en_US-ryan-high` (English) and
`it_IT-serena-high` (Italian) into Speech Dispatcher. GNOME shortcuts start playback in either
language and stop it.

Tested on Ubuntu 24.04 with GNOME 46.

### 1. Install packages and Reverb

```bash
sudo apt install speech-dispatcher speech-dispatcher-espeak-ng wl-clipboard alsa-utils pipx
cargo install --locked --path . --force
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
reverb --test --rate 50 --voice en_US-ryan-high
reverb --test --rate 50 --voice it_IT-serena-high --text "Ciao, questa è una prova."
```

`--rate` ranges from `-100` to `100`: `0` is normal speed, `50` about 1.5x, `100` about 2.9x.
`--voice` takes a name from `spd-say -o piper -L`; without it, `DefaultVoice` is used. To add a
voice, download it and add an `AddVoice` line. An unknown voice name plays nothing.

### 4. Keyboard shortcuts

On macOS the shortcut copies the selection first. This wrapper does the same with the Wayland
primary selection (the highlighted text), so there is no need to press Ctrl+C:

```bash
cat > ~/.local/bin/reverb-selection <<'EOF'
#!/bin/sh
# Copy the highlighted text to the clipboard, then pass it to Reverb.
text=$(wl-paste --primary --no-newline --type text 2>/dev/null)
if [ -n "$text" ]; then
    printf '%s' "$text" | wl-copy
fi
exec "$HOME/.cargo/bin/reverb" "$@"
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
gsettings set $K:$B/reverb-stop/ command "$HOME/.cargo/bin/reverb --stop"
gsettings set $K:$B/reverb-stop/ binding '<Control>bracketright'
```

The first `gsettings set` replaces any existing custom shortcuts; add them to the list to keep them.
The shortcuts are global, so these key combinations no longer reach other applications.
