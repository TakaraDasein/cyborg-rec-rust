# Sistema de Logs y Paneles Toggle - Implementado

## Cambios Realizados

### 1. Sistema de Logging Centralizado

**Nueva Función: `log_message()`**
```rust
fn log_message(logs: &Arc<Mutex<Vec<String>>>, level: &str, message: String, print: bool)
```

- Agrega logs a un buffer interno (`Arc<Mutex<Vec<String>>>`)
- Formato: `[HH:MM:SS] LEVEL mensaje`
- Mantiene los últimos 100 logs en memoria
- Opcionalmente imprime a stderr (para debugging externo)

**Logs Implementados:**
- `[DEBUG]` - Comandos ejecutados (wf-recorder, parecord)
- `[ERROR]` - Errores en detección de dispositivos

### 2. Nuevo Panel: System Logs

**Ubicación:** Debajo de "File Info" en la columna derecha

**Contenido:**
- Muestra los últimos 5 logs del sistema
- Formato truncado para caber en el panel (máx 25 chars)
- Se actualiza en tiempo real cuando hay nuevos logs

**Ejemplo Visual:**
```
┌─────────────────────┐
│ System Logs         │
├─────────────────────┤
│ [12:15:30] DEBUG w...
│ [12:15:35] DEBUG p...
│ [12:15:40] ERROR F...
└─────────────────────┘
```

### 3. Sistema de Toggle de Paneles

**Nuevas Teclas:**
- `[1]` - Toggle Statistics (Total Files, Total Size)
- `[2]` - Toggle Audio Config (Source)
- `[3]` - Toggle File Info (Name, Size, Duration)
- `[4]` - Toggle System Logs (NEW)

**Campos en App struct:**
```rust
struct App {
    // ... existing fields ...
    system_logs: Arc<Mutex<Vec<String>>>,
    show_statistics: bool,
    show_audio_config: bool,
    show_file_info: bool,
    show_system_logs: bool,
}
```

### 4. UI Dinámica

La columna de información ahora se construye dinámicamente:
- Solo renderiza paneles que están habilitados (`show_* == true`)
- Usa `Vec<String>` para concatenar secciones
- Más eficiente y modular

### 5. Help Bar Actualizado

**Antes:**
```
[g]Rec [s]Stop [m]Mode [c]Config [d]Del [r]Rename [o]Folder [↑↓]Nav [Enter]Play [q]Quit
```

**Después:**
```
[g]Rec [s]Stop [m]Mode [c]Config [1-4]Panels [d]Del [r]Rename [o]Folder [Enter]Play [q]Quit
```

## Flujo de Logging

```
Usuario presiona 'g' (grabar)
    ↓
get_audio_args_for_recording() se ejecuta
    ↓
Genera comando: wf-recorder --audio --audio-device=DEVICE
    ↓
log_message(&app.system_logs, "DEBUG", "wf-recorder command: ...", true)
    ↓
- Se imprime en stderr: [12:15:30] DEBUG wf-recorder command: ...
- Se agrega al buffer: system_logs.push("[12:15:30] DEBUG wf-recorder command: ...")
    ↓
UI se actualiza en el siguiente frame
    ↓
Panel "System Logs" muestra el nuevo log
```

## Beneficios

1. **Visibilidad Total:** Usuario ve exactamente qué comandos se ejecutan
2. **Debug Integrado:** No necesita mirar stderr en terminal separada
3. **UI Limpia:** Puede ocultar paneles que no necesita
4. **Historial:** Mantiene últimos 100 logs en memoria
5. **Troubleshooting:** Fácil verificar si el dispositivo correcto está siendo usado

## Verificación

### Para verificar que el Fifine USB se está usando:

1. Ejecutar la app
2. Presionar 'g' para grabar
3. Mirar el panel "System Logs"
4. Debe aparecer:
   ```
   [HH:MM:SS] DEBUG wf-recorder command: wf-recorder -g REGION -f FILE.mp4 --audio --audio-device=alsa_input.usb-3142_Fifine_Microphone-00.mono-fallback
   ```

5. **CRÍTICO:** Verificar que dice `--audio-device=alsa_input.usb-3142_Fifine_Microphone...`
6. **NO debe decir solo:** `--audio` (sin device especificado)

### Si aparece ERROR:

```
[HH:MM:SS] ERROR Failed to get audio device: Device not found
```

Significa que:
- El dispositivo en config.toml no existe
- Necesita ejecutar `./diagnose_audio.sh` para verificar

## Archivos Modificados

- `src/main.rs` (main.rs:215-227): App struct con nuevos campos
- `src/main.rs` (main.rs:613-638): Inicialización con system_logs y flags
- `src/main.rs` (main.rs:615-635): Función log_message()
- `src/main.rs` (main.rs:1118-1123): Logging en grabación de video
- `src/main.rs` (main.rs:1136-1142): Logging en errores de video
- `src/main.rs` (main.rs:1168-1174): Logging en grabación de audio
- `src/main.rs` (main.rs:1189-1195): Logging en errores de audio
- `src/main.rs` (main.rs:1257-1272): Teclas 1-4 para toggle
- `src/main.rs` (main.rs:1004-1095): UI dinámica con paneles toggleables
- `src/main.rs` (main.rs:1122-1127): Help bar actualizado

## Testing

Ejecutar:
```bash
./test_panels_and_logs.sh
```

Esto abrirá la app con instrucciones de prueba.

---

**Estado:** ✅ Compilado e instalado exitosamente  
**Versión:** 0.3.1  
**Fecha:** 2026-04-22 12:40
