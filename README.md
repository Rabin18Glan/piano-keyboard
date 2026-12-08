# Piano

A clean, low-latency desktop piano and contextual SATB choir instrument built in Rust with **GPUI** (`gpui-ce`) and a real-time polyphonic **`cpal`** synthesizer.

![Piano application screenshot](assets/screenshot.png)

## Download

Download the latest prebuilt release for your platform from [GitHub Releases](https://github.com/Rabin18Glan/piano-keyboard/releases):

| Platform | Package | Direct Download |
| --- | --- | --- |
| **Linux (x86_64)** | Debian / Ubuntu `.deb` | [piano-keyboard-linux-amd64.deb](https://github.com/Rabin18Glan/piano-keyboard/releases/latest/download/piano-keyboard-linux-amd64.deb) |
| **Windows (x64)** | Standalone `.exe` | [piano-keyboard-windows-x64.exe](https://github.com/Rabin18Glan/piano-keyboard/releases/latest/download/piano-keyboard-windows-x64.exe) |
| **macOS (Apple Silicon)** | Disk Image `.dmg` | [piano-keyboard-macos-arm64.dmg](https://github.com/Rabin18Glan/piano-keyboard/releases/latest/download/piano-keyboard-macos-arm64.dmg) |

- **Linux install:** `sudo apt install ./piano-keyboard-linux-amd64.deb` then launch **Piano** from your app menu or run `piano-keyboard`.
- **Windows:** Double-click `piano-keyboard-windows-x64.exe`.
- **macOS:** Open `piano-keyboard-macos-arm64.dmg` and drag **Piano.app** into **Applications**.

## Features

- **Low-Latency Keyboard Playback** — 128-frame (~2.7 ms at 48 kHz) audio buffer selection, PipeWire low-latency quantum (`128/48000`), optimized local DSP (`opt-level = 2`), instant audio dispatch on key-down, 32-voice polyphony, and stuck-note protection across octave shifts and window focus changes.
- **5 Focused Instruments** (`Tab` or top segmented switcher): **Piano**, **Rhodes**, **Synth**, **Organ**, and **Choir**.
- **Relative Chords** — pick any of the 12 roots (`C`..`B`), switch **Major** / **Minor**, and choose **Triad** (`C Dm Em F G Am Bdim C`), **7th**, or **Spread** voicings. Trigger chords with `1`–`8` (or `F1`–`F8` anytime) or click/drag the 8 chord cards. Includes an optional **Scale Guide** overlay on the keys.
- **Contextual SATB Choir (Choir preset only)** — when **Choir** is selected, a dedicated SATB bar appears for **Soprano**, **Alto**, **Tenor**, and **Bass** voice creation in your chosen key & scale, with **Aah / Ooh / Ohh** formant vowels and **Keys: Scale SATB** vs **Solo** mode. Other instruments stay pure piano/synth without choir interference.

## Shortcuts

| Shortcut | Action |
| --- | --- |
| `1`–`8` (or `F1`–`F8`) | Play the 8 relative chords (`I`–`VIII`) |
| `` ` `` (backtick) | Toggle `1`–`8` between chords and piano keys |
| `Z–M`, `Q–U`, `I–]` (+ sharp row) | Play piano notes |
| `Shift` + key | Higher velocity accent |
| `Space` (hold) | Sustain pedal |
| `←` / `→` | Shift octave down / up |
| `↑` / `↓` | Adjust volume |
| `Tab` | Switch instrument (`Piano` → `Rhodes` → `Synth` → `Organ` → `Choir`) |
| `Esc` | Silence all notes |

## Architecture

```text
src/
├── main.rs      # GPUI window bootstrap
├── music/       # MIDI notes, chord detection, relative chords, SATB voicing, keymaps
├── audio/       # Real-time polyphonic synth, formant choir DSP, low-latency cpal stream
└── ui/          # Minimal Zinc GPUI components (header, chord_deck, choir_deck, keyboard, footer, theme)
```

## Building Locally

```bash
./run.sh
```

Or with system `-dev` libraries installed directly:

```bash
cargo run --release
```

Run tests:

```bash
cargo test
```

## Creating a Release

Pushing a version tag matching `v*` automatically triggers `.github/workflows/release.yml`, which builds `.deb`, `.exe`, and `.dmg` packages and publishes them to GitHub Releases:

```bash
git tag v0.1.0
git push origin v0.1.0
```
