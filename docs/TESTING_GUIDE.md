# Audio System Redesign - Testing Guide

## Status: READY FOR TESTING

### Compilation Status
- ✅ **Compiles successfully** without errors
- ✅ **Clippy clean** - no warnings
- ✅ **All devices detected** correctly

---

## What Was Fixed

### 1. Critical Bug: Fallback to `--audio` only
**Before:** Code returned `vec!["--audio"]` when device not found
**After:** Returns `Result<Vec<String>, String>` - fails early with error message

### 2. System Audio Mode
**Before:** Could accidentally use input devices (microphones)
**After:** ONLY uses `.monitor` devices (Speaker monitor prioritized over HDMI)

### 3. Device Validation
**Before:** No validation before recording
**After:** Validates devices exist with `pactl list short sources` before starting

### 4. Error Handling
**Before:** Silent failures, unwrap/expect usage
**After:** Proper `Result<>` types, early returns, error messages logged

### 5. Logging
**Before:** No visibility into what commands were executed
**After:** Debug logging of all wf-recorder and parecord commands

---

## New Architecture

### Core Functions

```rust
// Main function - returns Result for proper error handling
fn get_audio_args_for_recording(
    source: AudioSource, 
    selected_mic: Option<&str>
) -> Result<Vec<String>, String>

// Validation - checks if device exists
fn validate_audio_device(device: &str) -> bool

// Detection functions
fn find_usb_microphone() -> Option<String>
fn find_first_input_device() -> Option<String>
fn find_system_monitor() -> Option<String>  // Speaker > non-HDMI > any

// Device selection logic
fn get_audio_device_for_source(
    source: AudioSource,
    selected_mic: Option<&str>
) -> Option<String>

// For parecord (audio-only mode)
fn get_audio_device_for_parecord(
    source: AudioSource,
    selected_mic: Option<&str>
) -> Result<String, String>
```

### Key Principles

1. **Always specify device**: Never use `--audio` alone
2. **Validate before use**: Check device exists before recording
3. **Fail early**: Return errors immediately with descriptive messages
4. **Log commands**: Debug output for troubleshooting
5. **Monitor for system**: System Audio ONLY uses `.monitor` devices

---

## Testing Checklist

### Test Environment
- ✅ Fifine USB: `alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback`
- ✅ Speaker Monitor: `alsa_output.pci-0000_00_1f.3-platform-skl_hda_dsp_generic.HiFi__Speaker__sink.monitor`
- ✅ Config has `selected_microphone` set to Fifine USB

### Test Cases

#### 1. VIDEO+AUDIO Mode - Microphone Source
- [ ] Run `cargo run`
- [ ] Verify UI shows "Microphone" as audio source
- [ ] Press 'g' to start recording
- [ ] Check stderr for debug log
- [ ] Expected: `[DEBUG] wf-recorder command: wf-recorder -g REGION -f FILE.mp4 --audio --audio-device=alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback`
- [ ] Record yourself speaking
- [ ] Press 's' to stop
- [ ] Play recording and verify Fifine USB audio (your voice)

#### 2. VIDEO+AUDIO Mode - System Audio Source
- [ ] Press 'c' to open config
- [ ] Change audio source to "System"
- [ ] Press ESC to return
- [ ] Start playing music/video on the system
- [ ] Press 'g' to start recording
- [ ] Check stderr for debug log
- [ ] Expected: `[DEBUG] wf-recorder command: wf-recorder -g REGION -f FILE.mp4 --audio --audio-device=alsa_output.pci-0000_00_1f.3-platform-skl_hda_dsp_generic.HiFi__Speaker__sink.monitor`
- [ ] Speak into microphone (should NOT be recorded)
- [ ] Press 's' to stop
- [ ] Play recording and verify:
  - ✓ System audio is present
  - ✓ NO microphone audio (critical!)

#### 3. AUDIO ONLY Mode - Microphone
- [ ] Press 'Tab' to switch to "AUDIO ONLY" mode
- [ ] Ensure audio source is "Microphone"
- [ ] Press 'g' to start recording
- [ ] Check stderr for debug log
- [ ] Expected: `[DEBUG] parecord command: parecord --device=alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback ...`
- [ ] Record yourself speaking
- [ ] Press 's' to stop
- [ ] Play .mp3 and verify Fifine USB audio

#### 4. AUDIO ONLY Mode - System Audio
- [ ] Press 'c' to change source to "System"
- [ ] Start playing music
- [ ] Press 'g' to start recording
- [ ] Check stderr for debug log
- [ ] Expected: `[DEBUG] parecord command: parecord --device=alsa_output.pci-0000_00_1f.3-platform-skl_hda_dsp_generic.HiFi__Speaker__sink.monitor ...`
- [ ] Speak into microphone (should NOT be recorded)
- [ ] Press 's' to stop
- [ ] Play .mp3 and verify only system audio

#### 5. Both Mode
- [ ] Press 'c' to change source to "Both"
- [ ] Start playing music
- [ ] Press 'g' to start recording
- [ ] Speak into Fifine USB microphone
- [ ] Press 's' to stop
- [ ] Play recording and verify both system + Fifine audio

#### 6. Audio Visualizer
- [ ] In idle state (not recording), observe audio graph
- [ ] With no sound, waves should be FLAT (threshold 0.02)
- [ ] Speak into microphone, waves should animate
- [ ] Stop speaking, waves should return to flat
- [ ] Expected: No jittery movement when silent

#### 7. Microphone Selection
- [ ] Press 'c' to open config
- [ ] Navigate to "Microphone" option
- [ ] Press Space to open microphone selector
- [ ] Verify Fifine USB is in the list
- [ ] Select different microphone
- [ ] Press Enter to confirm
- [ ] Verify selection is saved in config.toml

#### 8. Error Handling
- [ ] Manually edit config.toml
- [ ] Set `selected_microphone = "invalid_device_name"`
- [ ] Run `cargo run`
- [ ] Try to start recording with "Microphone" source
- [ ] Expected: `[ERROR] Failed to get audio device: ...` in stderr
- [ ] Recording should NOT start

---

## Quick Test Script

Run the verification script:
```bash
./test_new_audio_system.sh
```

This will verify:
- All devices are detected
- Config is correctly set
- Expected behavior for each mode

---

## Debug Tips

### Check actual command being run
Stderr will show:
```
[DEBUG] wf-recorder command: wf-recorder -g ... --audio --audio-device=DEVICE
```

Verify the `--audio-device=` parameter is:
- **Microphone mode**: USB microphone device
- **System mode**: `.monitor` device (Speaker monitor)
- **Both mode**: USB microphone device

### If wrong device is used
1. Check config.toml has correct `selected_microphone`
2. Run `./diagnose_audio.sh` to verify devices exist
3. Check debug log to see what command was executed
4. Verify no error messages in stderr

### If System Audio captures microphone
This is CRITICAL - it means a bug in the code:
1. Check debug log - should use `.monitor` device
2. Verify device name contains `.monitor`
3. Should NOT use any `alsa_input.*` device

---

## Files Changed

### Main Changes
- `src/main.rs` (lines 304-455): Complete audio system redesign
  - New functions for detection, validation, device selection
  - Error handling with Result<> types
  - Debug logging

### Test Scripts
- `diagnose_audio.sh`: Full audio diagnostics
- `test_new_audio_system.sh`: Verification script
- `test_audio_detection.sh`: Device detection test

### Documentation
- `AUDIO_ARCHITECTURE.md`: System design document
- `TESTING_GUIDE.md`: This file

---

## Next Steps After Testing

1. ✅ If all tests pass:
   - Update version to 0.4.0 in Cargo.toml
   - Update CHANGELOG.md
   - Update README.md with new audio system info
   - Consider release/commit

2. ❌ If tests fail:
   - Note which test failed
   - Check debug logs
   - Report issue for fixing

---

## Success Criteria

✅ **System is working correctly if:**
1. Microphone mode uses selected USB microphone
2. System Audio mode uses Speaker monitor
3. System Audio does NOT capture any microphone
4. Audio visualizer stays flat when silent
5. Debug logs show correct --audio-device parameter
6. No clippy warnings, clean compilation
7. Errors are displayed instead of silent failures
8. All three modes (Video, AudioOnly, Both) work correctly

---

**Date:** 2026-04-22  
**Version:** 0.4.0-dev  
**Status:** Ready for comprehensive testing
