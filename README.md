# 🎬 Cyborg REC

<div align="center">

![Version](https://img.shields.io/badge/version-0.4.0-orange)
![Rust](https://img.shields.io/badge/rust-1.94%2B-orange)
![License](https://img.shields.io/badge/license-MIT-blue)
![Platform](https://img.shields.io/badge/platform-Wayland-green)

**A powerful TUI screen recorder for Wayland with advanced audio management**

[Features](#features) • [Installation](#installation) • [Usage](#usage) • [Configuration](#configuration)

</div>

---

## 🌟 Features

### 🎥 Recording Modes
- **VIDEO+AUDIO** (mp4): Screen recording with integrated audio
- **AUDIO ONLY** (mp3): Audio-only recording without video
- Toggle between modes with `[m]` key

### 🎙️ Advanced Audio System
- **Microphone Mode**: Captures your voice
  - Auto-detects USB microphones (Fifine, Blue Yeti, etc.)
  - Falls back to internal microphones
- **System Audio Mode**: Captures ONLY system audio
  - Uses monitor devices (`.monitor`)
  - NO microphone audio - perfect for app demos
- **Both Mode**: Microphone + System Audio combined
- **Device Validation**: Verifies devices exist before recording
- **Real-time Logging**: See exactly what commands are executed

### 📊 Visual Interface
- **Audio Visualizer**: Real-time waveform display with 60 data points
- **System Logs Panel**: Shows DEBUG and ERROR messages with timestamps
- **Toggle Panels**: Hide/show panels with `[1-4]` keys
  - `[1]` Statistics
  - `[2]` Audio Config
  - `[3]` File Info
  - `[4]` System Logs
- **Progress Bar**: Visual recording progress up to 1 hour
- **File Manager**: List, play, delete, rename recordings

### ⚙️ Configuration
- Interactive configuration menu `[c]`
- Persistent settings in `~/.config/cyborg-rec/config.toml`
- Audio source selection (Microphone/System/Both)
- Microphone device picker
- Custom themes with RGB colors
- FPS and quality settings

---

## 📦 Installation

### Dependencies

**Arch Linux:**
```bash
sudo pacman -S wf-recorder slurp ffmpeg mpv pulseaudio lame
```

**Debian/Ubuntu:**
```bash
sudo apt install wf-recorder slurp ffmpeg mpv pulseaudio lame
```

**Required tools:**
- `wf-recorder` - Screen recording on Wayland
- `slurp` - Region selection
- `ffmpeg` - Video processing
- `mpv` - Video playback
- `pulseaudio` - Audio capture
- `lame` - MP3 encoding

### Build from Source

```bash
git clone https://github.com/TakaraDasein/cyborg-rec-rust.git
cd cyborg-rec-rust
cargo build --release
cargo install --path .
```

The binary will be installed as `cyborg-rec` in `~/.cargo/bin/`

### Quick Install

```bash
cargo install --git https://github.com/TakaraDasein/cyborg-rec-rust
```

---

## 🚀 Usage

### Run the Application

```bash
cyborg-rec
```

### Keyboard Shortcuts

#### Main Mode
- `g` - Start recording (selects region for video)
- `s` - Stop recording
- `m` - Toggle between VIDEO+AUDIO and AUDIO ONLY modes
- `c` - Open configuration menu
- `1-4` - Toggle panels (Statistics, Audio Config, File Info, System Logs)
- `d` - Delete selected file (with confirmation)
- `r` - Rename selected file
- `o` - Open recordings folder
- `↑/↓` - Navigate file list
- `Enter` - Play selected recording
- `q` - Quit

#### Configuration Mode
- `↑/↓` - Navigate options
- `←/→` - Change values
- `Space` - Open microphone selector (on Microphone option)
- `Enter` - Save and exit
- `Esc` - Cancel without saving

#### Delete Confirmation
- `y` - Confirm deletion
- `n` / `Esc` - Cancel

#### Rename Mode
- Type new name
- `Enter` - Confirm
- `Esc` - Cancel
- `Backspace` - Delete character

---

## ⚙️ Configuration

### Configuration File

Location: `~/.config/cyborg-rec/config.toml`

```toml
video_dir = "/home/username/Videos"
fps = 30
quality = "high"
audio_source = "Microphone"
selected_microphone = "alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback"

[theme]
primary_color = [255, 165, 0]    # Orange
secondary_color = [255, 0, 0]     # Red
text_color = [150, 150, 150]      # Gray
```

### Audio Sources

- **Microphone**: Captures your voice
  - Auto-detects USB microphones first
  - Falls back to internal microphones
  - Manual selection available in config menu

- **System Audio**: Captures ONLY system audio
  - Uses `.monitor` devices exclusively
  - NO microphone capture
  - Perfect for application demos with audio

- **Both**: Microphone + System combined
  - Uses microphone device
  - wf-recorder mixes both sources

### Quality Settings

- **low**: Fast encoding, larger files
- **medium**: Balanced
- **high**: Best quality, slower encoding

---

## 🏗️ Architecture

### Tech Stack

- **ratatui** - Terminal UI framework
- **crossterm** - Terminal manipulation
- **libpulse-binding** - Audio capture for visualization
- **serde + toml** - Configuration management
- **chrono** - Timestamps for logs
- **wf-recorder** - Screen recording with audio
- **parecord + lame** - Audio-only recording

### Audio System Design

The audio system is built with robustness and transparency:

1. **Device Detection**: Auto-detects USB microphones and system monitors
2. **Validation**: Verifies devices exist before recording starts
3. **Explicit Device Selection**: ALWAYS passes `--audio-device=<device>`
4. **Fail Early**: Returns errors immediately if device not found
5. **Logging**: All commands are logged with timestamps in System Logs panel

**Critical Rules:**
- Never use `--audio` without `--audio-device` (avoids unpredictable defaults)
- System Audio ONLY uses `.monitor` devices (never input devices)
- Validate before execute (no silent failures)

### Recording Commands

**Video with Microphone:**
```bash
wf-recorder -g <region> -f output.mp4 --audio --audio-device=alsa_input.usb-3142_Fifine_Microphone...
```

**Video with System Audio:**
```bash
wf-recorder -g <region> -f output.mp4 --audio --audio-device=alsa_output...HiFi__Speaker__sink.monitor
```

**Audio Only:**
```bash
parecord --device=<device> --format=s16le --rate=44100 --channels=2 | lame -r -s 44.1 -b 192 - output.mp3
```

---

## 🐛 Troubleshooting

### Check Audio Devices

List available devices:
```bash
pactl list short sources
```

Look for:
- USB microphones: `alsa_input.usb-*`
- Internal mics: `alsa_input.pci-*Mic*`
- System monitors: `*.monitor` (ends with `.monitor`)

### Verify Configuration

Check your config:
```bash
cat ~/.config/cyborg-rec/config.toml
```

Ensure `selected_microphone` matches a device from `pactl list short sources`

### Debug Mode

When recording, check the **System Logs** panel (toggle with `[4]`):
- Look for `[DEBUG] wf-recorder command: ...`
- Verify it includes `--audio-device=<correct-device>`
- Check for `[ERROR]` messages

### Common Issues

**Wrong microphone is used:**
- Open config menu `[c]`
- Navigate to "Microphone" option
- Press `Space` to select correct device
- Press `Enter` to save

**System Audio captures microphone:**
- This should NOT happen in v0.4.0+
- Check System Logs panel for the command
- Should use a `.monitor` device, not `alsa_input.*`

**No audio in recordings:**
- Verify device exists: `pactl list short sources | grep <device>`
- Check System Logs for errors
- Try different audio source in config menu

---

## 📸 Interface Layout

```
┌─────────────────────────────────────────────────────────────┐
│                 CYBORG          REC                         │
├─────────────────────────────────────────────────────────────┤
│ AUDIO INPUT  [Source: Microphone | Device: Fifine USB]     │
│     ●●●··●●●●··●●·                                          │
│    ●●●●··●●●●●●●●●●          (Real-time Waveform)          │
│   ●●●●●●●●●●●●●●●●●●●●                                      │
│    ●●●●··●●●●●●●●●●                                         │
│     ●●●··●●●●··●●·                                          │
├─────────────────────────────────────────────────────────────┤
│  ● IDLE - Mode: VIDEO+AUDIO                                 │
│                                                             │
├──────────────────────────┬──────────────────────────────────┤
│ Recent Recordings        │ ┏━━━━━━━━━━━━━━━━━━━━━━━━━━━┓  │
│ ▶ [VIDEO] captura-xxx    │ ┃    STATISTICS            ┃  │
│   ├─ 02:34 │ 45.2MB      │ ┗━━━━━━━━━━━━━━━━━━━━━━━━━━━┛  │
│ ▷ [AUDIO] audio-yyy      │  Total Files: 10                │
│   ├─ 10:15 │ 9.8MB       │  Total Size: 250MB              │
│                          │ ┌───────────────────────────┐  │
│                          │ │ Audio Config              │  │
│                          │ │ Source: Microphone        │  │
│                          │ └───────────────────────────┘  │
│                          │ ┌───────────────────────────┐  │
│                          │ │ File Info                 │  │
│                          │ │ Name: captura-xxx...      │  │
│                          │ │ Size: 45.2MB              │  │
│                          │ └───────────────────────────┘  │
│                          │ ┌───────────────────────────┐  │
│                          │ │ System Logs               │  │
│                          │ │ [12:34:56] DEBUG wf-rec...│  │
│                          │ └───────────────────────────┘  │
└──────────────────────────┴──────────────────────────────────┘
│ [g]Rec [s]Stop [m]Mode [c]Config [1-4]Panels [q]Quit       │
└─────────────────────────────────────────────────────────────┘
```

---

## 🛣️ Roadmap

- [ ] Pause/Resume recording
- [ ] Countdown timer before recording
- [ ] Video compression tool
- [ ] Format conversion
- [ ] Recording history with graphs
- [ ] Webcam overlay support
- [ ] Custom keyboard shortcuts
- [ ] Export to different formats

---

## 📄 License

MIT License - see [LICENSE](LICENSE) file for details

---

## 👤 Author

**Takara Dasein**

Developed for Cyborg Town

---

## 🙏 Acknowledgments

- Built with [Ratatui](https://github.com/ratatui-org/ratatui)
- Uses [wf-recorder](https://github.com/ammen99/wf-recorder) for Wayland screen capture
- Audio visualization inspired by terminal audio visualizers

---

<div align="center">

**Made with ❤️ and Rust**

If you find this useful, give it a ⭐!

</div>
