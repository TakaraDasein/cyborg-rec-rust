# Changelog

## [0.4.0] - 2026-04-22

### 🎉 Major Release: Audio System Overhaul

### Added
- **System Logs Panel**: Real-time logging of commands and errors
  - Shows last 5 logs with timestamps `[HH:MM:SS]`
  - Toggle with `[4]` key
  - DEBUG and ERROR level messages
- **Panel Toggle System**: Hide/show UI panels with `[1-4]` keys
  - `[1]` Statistics
  - `[2]` Audio Config  
  - `[3]` File Info
  - `[4]` System Logs (NEW)
- **Audio Info in Waveform**: Device information displayed alongside "AUDIO INPUT"
  - Shows current source and device name
  - Auto-detects device names (Fifine USB, Internal Mic, etc.)
- **Centralized Logging System**: All commands logged with timestamps
- **Binary renamed**: `rust-video-recorder` → `cyborg-rec`

### Changed
- **Complete audio system redesign** (CRITICAL)
  - ALWAYS passes `--audio-device=<device>` (never just `--audio`)
  - Validates devices exist before recording
  - System Audio EXCLUSIVELY uses `.monitor` devices
  - Fails early with descriptive error messages
- **Architecture improvements**:
  - New functions: `validate_audio_device()`, `find_usb_microphone()`, `find_system_monitor()`
  - Returns `Result<>` for proper error handling
  - Device detection prioritizes USB → Internal → Any
- Help bar updated to show `[1-4]Panels`
- Version bumped to 0.4.0

### Fixed
- **CRITICAL: Wrong audio device selection** 
  - System Audio was not using monitors correctly
  - Microphone selection was not being applied
  - Default fallback was using wrong device
- **Silent failures**: Now shows errors in System Logs panel
- **No visibility**: Users couldn't see what commands were executed

### Technical Details
- `log_message()` function for centralized logging
- `Arc<Mutex<Vec<String>>>` for thread-safe log storage
- Dynamic UI construction based on panel visibility flags
- Clippy clean, no warnings

---

## [0.3.1] - 2026-04-22

### Added
- **Selector de micrófono interactivo**: Elige tu micrófono específico desde el menú (Space en Config)
- Listado de todos los micrófonos disponibles con nombres amigables
- Threshold de silencio (0.02): las ondas se quedan quietas cuando no hay audio
- Auto-detección mejorada de dispositivos USB (Fifine, Blue Yeti, etc.)
- Soporte completo para System Audio (solo loopback, sin micrófonos)

### Changed
- UI limpia: metadata movida de visualización a estadísticas  
- System Audio ahora usa exclusivamente monitores (no captura micrófonos)
- Both mode ahora usa el micrófono seleccionado correctamente
- Ondas de audio muestran línea plana en silencio (más estable)

### Fixed
- **System Audio no grababa correctamente** (ahora usa `--audio-device` con monitor)
- **Both mode usaba micrófono incorrecto** (ahora respeta selección manual)
- **Ondas de audio se movían sin sonido** (threshold implementado)
- Micrófonos USB externos (Fifine) no se detectaban

## [0.3.0] - 2026-04-22

### Added
- Menú de configuración interactivo (tecla `[c]`)
- Tres modos de audio: Microphone, System, Both
- Selección de fuente de audio con flechas ←→
- Visualización de ondas (waveform) con 60 puntos
- 5 niveles de altura para ondas usando caracteres ●·
- Configuración persistente de audio_source

### Changed
- Audio integrado por defecto en grabaciones de video
- Dos áreas separadas: Audio Visualizer + Progress Bar
- Layout mejorado con metadata en estadísticas

## [0.2.1] - 2026-04-21

### Added
- Dos modos de grabación: VIDEO+AUDIO (mp4) y AUDIO ONLY (mp3)
- Toggle entre modos con tecla [m]
- Indicador visual de tipo de archivo: [VIDEO] o [AUDIO]
- Áreas separadas para Audio Visualizer y Progress Bar

## [0.2.0] - 2026-04-21

### Added
- Sistema de configuración persistente con serde + toml
- Función eliminar videos con confirmación (d → y/n)
- Función renombrar videos (r → escribir → Enter)
- Temas personalizables (colores RGB)
- Visualizador de audio en tiempo real con libpulse-binding

## [0.1.0] - 2026-04-20

### Added
- Banner ASCII "Cyborg REC" con animación de REC
- Layout de dos columnas (60% videos | 40% estadísticas)
- Metadata de videos: nombre, tamaño, duración con ffprobe
- Progress bar que se llena hasta 1 hora
- Navegación y reproducción con mpv
- Grabación de pantalla con wf-recorder + slurp
- Gestión básica de archivos
