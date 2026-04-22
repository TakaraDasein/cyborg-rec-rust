# Diagnostic Scripts

This folder contains utility scripts for troubleshooting audio issues.

## diagnose_audio.sh

Comprehensive audio diagnostics tool that shows:
- All available audio devices (microphones and monitors)
- Default source configuration
- Recommended commands for each device type
- Manual test procedures

Usage:
```bash
./scripts/diagnose_audio.sh
```

## test_audio_detection.sh

Tests the device detection logic to verify:
- USB microphones are detected
- System monitors are found
- Device validation works correctly

Usage:
```bash
./scripts/test_audio_detection.sh
```

---

These scripts use `pactl` to interact with PulseAudio/PipeWire.
