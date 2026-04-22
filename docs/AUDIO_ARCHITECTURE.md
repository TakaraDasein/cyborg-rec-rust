# ARQUITECTURA DEL SISTEMA DE AUDIO - Cyborg REC

## OBJETIVO
Sistema de audio robusto, predecible y escalable para grabar diferentes fuentes de audio con total control.

## PRINCIPIOS DE DISEÑO

### 1. SEPARACIÓN DE RESPONSABILIDADES
- **AudioDeviceManager**: Detectar y listar dispositivos
- **AudioRecordingStrategy**: Definir cómo grabar cada tipo de fuente
- **CommandBuilder**: Construir comandos de grabación
- **Validator**: Validar que los dispositivos existen antes de grabar

### 2. TIPOS DE FUENTES DE AUDIO

```rust
enum AudioSource {
    Microphone,      // Solo micrófono (seleccionado manualmente)
    SystemAudio,     // Solo audio del sistema (monitor)
    MicrophonePlusSystem,  // Ambos (requiere configuración especial)
}
```

### 3. FLUJO DE GRABACIÓN

```
Usuario selecciona fuente
        ↓
Validator verifica dispositivo existe
        ↓
Strategy determina comando correcto
        ↓
CommandBuilder construye args
        ↓
Execute grabación
```

## REGLAS INMUTABLES

### REGLA 1: SIEMPRE usar --audio-device
**NUNCA** usar solo `--audio` sin especificar device.

```bash
# ❌ MAL (usa default source, impredecible)
wf-recorder --audio

# ✅ BIEN (control total)
wf-recorder --audio --audio-device=DEVICE_EXACTO
```

### REGLA 2: Validar antes de grabar
Verificar que el dispositivo existe ANTES de iniciar grabación.

### REGLA 3: System Audio = SOLO monitor
System Audio NUNCA debe usar dispositivos input.

```bash
# ✅ CORRECTO
alsa_output.pci-0000_00_1f.3-platform-skl_hda_dsp_generic.HiFi__Speaker__sink.monitor

# ❌ INCORRECTO (es un micrófono)
alsa_input.pci-0000_00_1f.3-platform-skl_hda_dsp_generic.HiFi__Mic1__source
```

### REGLA 4: Microphone = Dispositivo seleccionado explícitamente
El usuario SIEMPRE elige su micrófono manualmente.

### REGLA 5: Logging claro
Cada grabación debe logear el comando exacto ejecutado.

## IMPLEMENTACIÓN

### Módulo: AudioDeviceManager

```rust
struct AudioDevice {
    id: String,
    name: String,
    device_type: DeviceType,
    is_available: bool,
}

enum DeviceType {
    Microphone,
    Monitor,
}

impl AudioDeviceManager {
    fn list_microphones() -> Vec<AudioDevice>
    fn list_monitors() -> Vec<AudioDevice>
    fn get_device_by_id(id: &str) -> Option<AudioDevice>
    fn validate_device(id: &str) -> bool
}
```

### Módulo: RecordingStrategy

```rust
trait RecordingStrategy {
    fn build_command(&self, config: &Config) -> Result<Command, AudioError>;
    fn validate(&self, config: &Config) -> Result<(), AudioError>;
}

struct MicrophoneStrategy;
struct SystemAudioStrategy;
struct BothStrategy;
```

### Módulo: CommandBuilder

```rust
struct CommandBuilder {
    command: String,
    args: Vec<String>,
}

impl CommandBuilder {
    fn video(region: &str, output: &str) -> Self
    fn audio_device(device: &str) -> Self
    fn build() -> Command
}
```

## CASOS DE USO

### Caso 1: Grabar con Fifine USB

```rust
// Usuario selecciona en UI: Fifine USB
config.selected_microphone = Some("alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback");
config.audio_source = AudioSource::Microphone;

// Sistema valida
AudioDeviceManager::validate_device(&config.selected_microphone)?;

// Strategy construye comando
MicrophoneStrategy::build_command(&config);

// Resultado:
// wf-recorder -g REGION -f output.mp4 --audio --audio-device=alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback
```

### Caso 2: Grabar solo System Audio

```rust
// Usuario selecciona en UI: System Audio
config.audio_source = AudioSource::SystemAudio;

// Sistema detecta monitor automáticamente
let monitor = AudioDeviceManager::list_monitors()
    .iter()
    .find(|m| m.name.contains("Speaker"))
    .unwrap();

// Strategy construye comando
SystemAudioStrategy::build_command(&config);

// Resultado:
// wf-recorder -g REGION -f output.mp4 --audio --audio-device=alsa_output...Speaker__sink.monitor
```

### Caso 3: Mic + System (Both)

```rust
// Usuario selecciona en UI: Mic + System
config.selected_microphone = Some("alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback");
config.audio_source = AudioSource::MicrophonePlusSystem;

// Strategy usa técnica avanzada (múltiples sources o sink virtual)
BothStrategy::build_command(&config);

// Resultado: Usa técnica apropiada para capturar ambos
```

## ERRORES COMUNES A EVITAR

### ❌ Error 1: Fallback a --audio sin device
```rust
// MAL
if let Some(device) = get_device() {
    vec!["--audio", "--audio-device", device]
} else {
    vec!["--audio"]  // ← ESTO ES MALO
}
```

```rust
// BIEN
if let Some(device) = get_device() {
    vec!["--audio", "--audio-device", device]
} else {
    return Err("No device available");  // ← FALLA TEMPRANO
}
```

### ❌ Error 2: No validar dispositivo antes
```rust
// MAL
fn record() {
    wf_recorder.start();  // ¿El device existe?
}
```

```rust
// BIEN
fn record() -> Result<()> {
    validate_device()?;  // ← VALIDA PRIMERO
    wf_recorder.start();
}
```

### ❌ Error 3: System Audio usa input
```rust
// MAL
SystemAudio => get_any_device()  // Puede retornar micrófono

// BIEN
SystemAudio => get_monitor_device()  // SOLO monitores
```

## BENEFICIOS DEL REDISEÑO

1. **Predecible**: Cada fuente tiene su estrategia clara
2. **Testeable**: Cada módulo se puede probar independientemente
3. **Escalable**: Fácil agregar nuevas fuentes (HDMI, Bluetooth, etc.)
4. **Debuggeable**: Logging claro de comandos ejecutados
5. **Robusto**: Validación antes de ejecutar
6. **Mantenible**: Código organizado por responsabilidades

## PRÓXIMOS PASOS

1. Implementar AudioDeviceManager
2. Crear RecordingStrategy trait y sus implementaciones
3. Refactorizar get_audio_args_for_recording
4. Agregar logging de comandos
5. Implementar validación pre-grabación
6. Tests unitarios por módulo
