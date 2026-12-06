# Reverb

Reverb reads clipboard text aloud. Select text, trigger a shortcut, and keep working while it speaks.

| Platform | Speech engine |
| --- | --- |
| macOS | `say` |
| Linux | Speech Dispatcher (`spd-say`), eSpeak NG or eSpeak |
| Windows | `System.Speech.SpeechSynthesizer` via Windows PowerShell |

## Installation

Download a prebuilt archive from the [GitHub Releases](https://github.com/amarilz/reverb/releases) page and extract the executable. Rust and Cargo are only needed when building from source. Releases include macOS and Linux for x86-64 and ARM64, plus Windows x86-64.

For installation commands, platform dependencies and global shortcuts, see [macOS with Hammerspoon](SETUP.md#macos-hammerspoon) and [Linux with GNOME and Piper](SETUP.md#linux-ubuntu-gnome-on-wayland).

### From source

Install Rust 1.89 or newer and Cargo.

```bash
git clone https://github.com/amarilz/reverb
cd reverb
cargo install --locked --path . --force # installs into ~/.cargo/bin by default
```

On Linux, install a clipboard reader (`wl-clipboard`, `xclip` or `xsel`) and at least one speech engine. For Speech Dispatcher, install `spd-say` and make the dispatcher available through its normal user socket or `SPEECHD_ADDRESS`.
On Windows, the app uses Windows PowerShell and the installed System.Speech voices.

## Configuration

Reverb uses built-in defaults. Set the voice and rate with `--voice` and `--rate`, or load a JSON file explicitly with `--config <path>`. To create a sample `config.json` in the current directory, run:

```bash
reverb --init-config
```

Example configuration for Italian speech on macOS:

```json
{
  "voice": "Alice",
  "rate": "620"
}
```

### JSON fields

| Key                   | Type   | Default                 | Description               |
|-----------------------|--------|-------------------------|---------------------------|
| `voice`               | string | `""`                    | TTS voice name            |
| `rate`                | string | `""`                    | Speaking rate             |
| `pitch`               | string | `""`                    | Pitch (Linux only)        |
| `prefer_linux_engine` | string | `"spd-say"`             | `"spd-say"`, `"espeak-ng"` or `"espeak"` |
| `test_text`           | string | `"Hi, this is a test."` | Text used by `--test`     |

## Usage

```bash
reverb [flags]
```

| Flag              | Description                             |
|-------------------|-----------------------------------------|
| `--config <path>` | Path to config file                     |
| `--queue`         | Queue speech requests FIFO-style        |
| `--skip-code`     | Skip fenced Markdown code blocks        |
| `--stop`          | Stop current speech and clear the queue |
| `--list-voices`   | Print available voices                  |
| `--test`          | Speak the configured `test_text`        |
| `--init-config`   | Generate a default config file          |
| `--version`       | Print the version                       |
| `--voice <name>`  | Override voice                          |
| `--rate <value>`  | Override rate                           |
| `--pitch <value>` | Override pitch                          |
| `--text <string>` | Override `test_text`                    |

## Playback queue

Use `--queue` to play multiple requests in submission order.

```bash
reverb --queue --skip-code --voice Alice --rate 620
```

Queued requests play one at a time in FIFO order, each with the settings it was
submitted with. Reverb stores pending jobs and playback control files in the user
state directory, independent of the installed binary. On macOS this is
`~/Library/Application Support/reverb`. Regular playback is silent on the command
line. Errors go to standard error.

## Skipping Markdown code blocks

Use `--skip-code` to skip fenced Markdown code blocks during playback.

Example:

````markdown
This will be spoken.

```go
fmt.Println("this will be skipped")
```
````

Inline code using single backticks is preserved.

## Development and releases

Build a local executable with `cargo build --release --locked`. The binary is in `target/release/`. Run `make release` to copy a build for the current platform into `dist/`. To build for another platform, use `make release-<rust-target>`; `make release-all` builds all five targets when their Rust targets, linkers and SDKs are configured.

Edit the root `VERSION` file and run `make sync-version`. This updates the Cargo package version in `Cargo.toml` and `Cargo.lock`. Commit all three files so Cargo, `reverb --version` and GitHub Releases report the same version. Push to `main` or run the Release workflow manually from `main`. GitHub Actions tests and packages each target, creates the corresponding `v<version>` tag, and publishes the archives with release notes generated from Conventional Commits. Published versions are skipped.
