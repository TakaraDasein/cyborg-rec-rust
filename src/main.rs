use crossterm::{
    event::{self, Event, KeyCode},
    execute, terminal,
};
use libpulse_binding::sample::{Format, Spec};
use libpulse_binding::stream::Direction as PulseDirection;
use libpulse_simple_binding::Simple;
use ratatui::{prelude::*, widgets::*};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const BANNER_CYBORG: &str = r#"
  ██████╗██╗   ██╗██████╗  ██████╗ ██████╗  ██████╗ 
 ██╔════╝╚██╗ ██╔╝██╔══██╗██╔═══██╗██╔══██╗██╔════╝ 
 ██║      ╚████╔╝ ██████╔╝██║   ██║██████╔╝██║  ███╗
 ██║       ╚██╔╝  ██╔══██╗██║   ██║██╔══██╗██║   ██║
 ╚██████╗   ██║   ██████╔╝╚██████╔╝██║  ██║╚██████╔╝
  ╚═════╝   ╚═╝   ╚═════╝  ╚═════╝ ╚═╝  ╚═╝ ╚═════╝ "#;

const BANNER_REC: &str = r#"
 ██████╗ ███████╗ ██████╗
 ██╔══██╗██╔════╝██╔════╝
 ██████╔╝█████╗  ██║     
 ██╔══██╗██╔══╝  ██║     
 ██║  ██║███████╗╚██████╗
 ╚═╝  ╚═╝╚══════╝ ╚═════╝"#;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
enum AudioSource {
    #[default]
    Microphone,    // Solo micrófono
    System,        // Solo audio del sistema
    Both,          // Micrófono + sistema (mixto)
}

impl AudioSource {
    fn as_str(&self) -> &str {
        match self {
            AudioSource::Microphone => "Microphone",
            AudioSource::System => "System Audio",
            AudioSource::Both => "Mic + System",
        }
    }

    fn next(&self) -> Self {
        match self {
            AudioSource::Microphone => AudioSource::System,
            AudioSource::System => AudioSource::Both,
            AudioSource::Both => AudioSource::Microphone,
        }
    }

    fn prev(&self) -> Self {
        match self {
            AudioSource::Microphone => AudioSource::Both,
            AudioSource::System => AudioSource::Microphone,
            AudioSource::Both => AudioSource::System,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum RecordingMode {
    Video,     // mp4 con audio integrado
    AudioOnly, // mp3 solo audio
}

impl RecordingMode {
    fn as_str(&self) -> &str {
        match self {
            RecordingMode::Video => "VIDEO+AUDIO",
            RecordingMode::AudioOnly => "AUDIO ONLY",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Config {
    #[serde(default = "default_video_dir")]
    video_dir: String,
    #[serde(default = "default_fps")]
    fps: u32,
    #[serde(default = "default_quality")]
    quality: String,
    #[serde(default)]
    audio_source: AudioSource,
    #[serde(default)]
    selected_microphone: Option<String>, // Dispositivo de micrófono específico
    #[serde(default)]
    theme: ThemeConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct ThemeConfig {
    #[serde(default = "default_primary_color")]
    primary_color: (u8, u8, u8),
    #[serde(default = "default_secondary_color")]
    secondary_color: (u8, u8, u8),
    #[serde(default = "default_text_color")]
    text_color: (u8, u8, u8),
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            primary_color: default_primary_color(),
            secondary_color: default_secondary_color(),
            text_color: default_text_color(),
        }
    }
}

fn default_video_dir() -> String {
    dirs::video_dir()
        .unwrap_or_else(|| PathBuf::from("/home/efren-cyborg/Videos"))
        .to_string_lossy()
        .to_string()
}

fn default_fps() -> u32 {
    30
}

fn default_quality() -> String {
    "high".to_string()
}

fn default_primary_color() -> (u8, u8, u8) {
    (255, 165, 0)
}

fn default_secondary_color() -> (u8, u8, u8) {
    (255, 0, 0)
}

fn default_text_color() -> (u8, u8, u8) {
    (150, 150, 150)
}

impl Default for Config {
    fn default() -> Self {
        Self {
            video_dir: default_video_dir(),
            fps: default_fps(),
            quality: default_quality(),
            audio_source: AudioSource::default(),
            selected_microphone: None,
            theme: ThemeConfig::default(),
        }
    }
}

impl Config {
    fn load() -> Self {
        let config_path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&config_path)
            && let Ok(config) = toml::from_str(&content)
        {
            config
        } else {
            let default = Self::default();
            let _ = default.save();
            default
        }
    }

    fn save(&self) -> io::Result<()> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self).unwrap_or_default();
        fs::write(&config_path, content)?;
        Ok(())
    }

    fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("/home/efren-cyborg/.config"))
            .join("cyborg-rec")
            .join("config.toml")
    }
}

enum RecorderState {
    Idle,
    Recording {
        start: Instant,
        child: Child,
        mode: RecordingMode,
    },
}

enum AppMode {
    Normal,
    ConfirmDelete,
    Renaming { input: String },
    Config { selected_option: usize },
    SelectMicrophone { selected_index: usize, microphones: Vec<(String, String)> }, // (device, friendly_name)
}

struct VideoInfo {
    name: String,
    size: u64,
    duration: String,
}

struct App {
    state: RecorderState,
    selected: usize,
    mode: AppMode,
    recording_mode: RecordingMode,
    config: Config,
    audio_levels: Arc<Mutex<Vec<f32>>>,
    system_logs: Arc<Mutex<Vec<String>>>,
    show_statistics: bool,
    show_audio_config: bool,
    show_file_info: bool,
    show_system_logs: bool,
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2}GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1}MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.0}KB", bytes as f64 / KB as f64)
    } else {
        format!("{}B", bytes)
    }
}

fn get_video_duration(path: &Path) -> String {
    if let Ok(output) = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path.to_str().unwrap_or(""),
        ])
        .output()
        && let Ok(duration_str) = String::from_utf8(output.stdout)
        && let Ok(seconds) = duration_str.trim().parse::<f64>()
    {
        let mins = (seconds / 60.0) as u64;
        let secs = (seconds % 60.0) as u64;
        return format!("{:02}:{:02}", mins, secs);
    }
    "??:??".to_string()
}

fn list_videos(config: &Config) -> Vec<VideoInfo> {
    let mut files = vec![];
    if let Ok(entries) = fs::read_dir(&config.video_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(ext) = path.extension()
                && (ext == "mp4" || ext == "mp3")
                && let Some(name) = path.file_name().and_then(|n| n.to_str())
            {
                let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let duration = get_video_duration(&path);
                files.push(VideoInfo {
                    name: name.to_string(),
                    size,
                    duration,
                });
            }
        }
    }
    files.sort_by(|a, b| b.name.cmp(&a.name));
    files.truncate(10);
    files
}

fn delete_video(config: &Config, video_name: &str) -> io::Result<()> {
    let path = PathBuf::from(&config.video_dir).join(video_name);
    fs::remove_file(path)
}

fn rename_video(config: &Config, old_name: &str, new_name: &str) -> io::Result<()> {
    let old_path = PathBuf::from(&config.video_dir).join(old_name);
    let mut new_path = PathBuf::from(&config.video_dir).join(new_name);

    if new_path.extension().is_none()
        && let Some(ext) = old_path.extension()
    {
        new_path.set_extension(ext);
    }

    fs::rename(old_path, new_path)
}

// ═══════════════════════════════════════════════════════════════
// AUDIO SYSTEM - Arquitectura robusta y escalable
// ═══════════════════════════════════════════════════════════════

/// Obtener dispositivo de audio específico según configuración
/// REGLA: SIEMPRE retorna un device o None (nunca fallback silencioso)
fn get_audio_device_for_source(source: AudioSource, selected_mic: Option<&str>) -> Option<String> {
    match source {
        AudioSource::Microphone => {
            // PRIORIDAD 1: Micrófono seleccionado manualmente
            if let Some(mic) = selected_mic {
                // Validar que el device existe
                if validate_audio_device(mic) {
                    return Some(mic.to_string());
                }
            }
            
            // PRIORIDAD 2: Auto-detectar micrófonos USB
            if let Some(usb_mic) = find_usb_microphone() {
                return Some(usb_mic);
            }
            
            // PRIORIDAD 3: Primer micrófono input disponible
            find_first_input_device()
        }
        AudioSource::System => {
            // SOLO monitores - NUNCA usar dispositivos input
            find_system_monitor()
        }
        AudioSource::Both => {
            // Para "Both": usa el micrófono seleccionado
            // La captura de sistema se hace automáticamente en wf-recorder
            if let Some(mic) = selected_mic
                && validate_audio_device(mic)
            {
                return Some(mic.to_string());
            }
            find_usb_microphone().or_else(find_first_input_device)
        }
    }
}

/// Validar que un dispositivo de audio existe
fn validate_audio_device(device: &str) -> bool {
    if let Ok(output) = Command::new("pactl")
        .args(["list", "short", "sources"])
        .output()
        && let Ok(list) = String::from_utf8(output.stdout)
    {
        list.lines().any(|line| line.contains(device))
    } else {
        false
    }
}

/// Encontrar micrófono USB (Fifine, Blue Yeti, etc.)
fn find_usb_microphone() -> Option<String> {
    if let Ok(output) = Command::new("pactl")
        .args(["list", "short", "sources"])
        .output()
        && let Ok(list) = String::from_utf8(output.stdout)
    {
        for line in list.lines() {
            if line.contains("usb") && !line.contains(".monitor")
                && let Some(device) = line.split_whitespace().nth(1)
            {
                return Some(device.to_string());
            }
        }
    }
    None
}

/// Encontrar primer dispositivo input (no monitor)
fn find_first_input_device() -> Option<String> {
    if let Ok(output) = Command::new("pactl")
        .args(["list", "short", "sources"])
        .output()
        && let Ok(list) = String::from_utf8(output.stdout)
    {
        for line in list.lines() {
            if line.contains("input") && !line.contains(".monitor")
                && let Some(device) = line.split_whitespace().nth(1)
            {
                return Some(device.to_string());
            }
        }
    }
    None
}

/// Encontrar monitor del sistema (Speaker > no-HDMI > cualquiera)
fn find_system_monitor() -> Option<String> {
    if let Ok(output) = Command::new("pactl")
        .args(["list", "short", "sources"])
        .output()
        && let Ok(list) = String::from_utf8(output.stdout)
    {
        let mut monitors = Vec::new();
        
        // Recolectar todos los monitores
        for line in list.lines() {
            if line.contains(".monitor")
                && let Some(device) = line.split_whitespace().nth(1)
            {
                monitors.push(device.to_string());
            }
        }
        
        // PRIORIDAD 1: Monitor de Speaker
        for monitor in &monitors {
            if monitor.contains("Speaker") && monitor.contains(".monitor") {
                return Some(monitor.clone());
            }
        }
        
        // PRIORIDAD 2: Monitor no-HDMI
        for monitor in &monitors {
            if !monitor.contains("HDMI") {
                return Some(monitor.clone());
            }
        }
        
        // PRIORIDAD 3: Cualquier monitor
        monitors.first().cloned()
    } else {
        None
    }
}

/// Construir argumentos de audio para wf-recorder
/// REGLA CRÍTICA: SIEMPRE incluye --audio-device, NUNCA usar solo --audio
fn get_audio_args_for_recording(source: AudioSource, selected_mic: Option<&str>) -> Result<Vec<String>, String> {
    let device = get_audio_device_for_source(source, selected_mic)
        .ok_or_else(|| format!("No audio device found for source: {:?}", source))?;
    
    // SIEMPRE especificar device explícitamente
    Ok(vec![
        "--audio".to_string(),
        format!("--audio-device={}", device)
    ])
}

/// Construir argumentos de audio para parecord (audio-only mode)
fn get_audio_device_for_parecord(source: AudioSource, selected_mic: Option<&str>) -> Result<String, String> {
    let device = get_audio_device_for_source(source, selected_mic)
        .ok_or_else(|| format!("No audio device found for source: {:?}", source))?;
    
    Ok(format!("--device={}", device))
}

/// Listar todos los micrófonos disponibles con nombres amigables (para UI)
fn list_microphones() -> Vec<(String, String)> {
    let mut microphones = Vec::new();
    
    if let Ok(output) = Command::new("pactl")
        .args(["list", "short", "sources"])
        .output()
        && let Ok(list) = String::from_utf8(output.stdout)
    {
        for line in list.lines() {
            if !line.contains(".monitor")
                && let Some(device) = line.split_whitespace().nth(1)
            {
                // Crear nombre amigable
                let friendly_name = if device.contains("usb") {
                    if device.contains("Fifine") {
                        "Fifine USB Microphone".to_string()
                    } else {
                        "USB Microphone".to_string()
                    }
                } else if device.contains("Mic1") {
                    "Internal Microphone 1".to_string()
                } else if device.contains("Mic2") {
                    "Internal Microphone 2".to_string()
                } else {
                    "Microphone".to_string()
                };
                
                microphones.push((device.to_string(), friendly_name));
            }
        }
    }
    
    microphones
}

// ═══════════════════════════════════════════════════════════════
// END AUDIO SYSTEM
// ═══════════════════════════════════════════════════════════════

// Thread de captura de audio para visualización con ondas
fn start_audio_capture(audio_levels: Arc<Mutex<Vec<f32>>>) {
    thread::spawn(move || {
        let spec = Spec {
            format: Format::S16le,
            channels: 2, // Estéreo para mejor visualización
            rate: 44100,
        };

        if let Ok(recorder) = Simple::new(
            None,
            "Cyborg REC Visualizer",
            PulseDirection::Record,
            None,
            "Audio Capture",
            &spec,
            None,
            None,
        ) {
            let mut buffer = vec![0u8; 4096]; // Buffer más grande para más detalle
            loop {
                if recorder.read(&mut buffer).is_ok() {
                    let samples: Vec<i16> = buffer
                        .chunks_exact(2)
                        .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
                        .collect();

                    // Crear 60 puntos de onda para visualización fluida
                    let points = 60;
                    let chunk_size = samples.len() / points;
                    let mut levels = Vec::new();

                    for i in 0..points {
                        let start = i * chunk_size;
                        let end = (start + chunk_size).min(samples.len());
                        let chunk = &samples[start..end];

                        // Calcular amplitud promedio (no RMS, sino valor directo para ondas)
                        let avg: f32 = chunk.iter().map(|&s| s as f32).sum::<f32>()
                            / chunk.len() as f32;

                        // Normalizar a rango -1.0 a 1.0
                        let normalized = (avg / 32768.0).clamp(-1.0, 1.0);
                        levels.push(normalized);
                    }

                    if let Ok(mut data) = audio_levels.lock() {
                        *data = levels;
                    }
                }
                thread::sleep(Duration::from_millis(30)); // Más frecuente para ondas suaves
            }
        }
    });
}

// Renderizar ondas de audio (waveform)
fn render_audio_waveform(levels: &[f32]) -> Vec<String> {
    if levels.is_empty() {
        return vec![
            " ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━".to_string(),
            " No audio input detected".to_string(),
        ];
    }

    // Threshold: si el nivel es muy bajo, considerarlo como silencio
    const THRESHOLD: f32 = 0.02;
    
    // Verificar si hay audio significativo
    let has_audio = levels.iter().any(|&level| level.abs() > THRESHOLD);
    
    if !has_audio {
        // Sin audio: mostrar línea plana en el centro
        let height = 5;
        let mut lines = vec![String::new(); height];
        let mid = height / 2;
        
        for (line_idx, line) in lines.iter_mut().enumerate().take(height) {
            if line_idx == mid {
                *line = " ━".repeat(levels.len());
            } else {
                *line = "  ".repeat(levels.len());
            }
        }
        return lines;
    }

    // Con audio: renderizar ondas normalmente
    let height = 5;
    let mut lines = vec![String::new(); height];

    for &level in levels {
        // Aplicar threshold
        let filtered_level = if level.abs() < THRESHOLD { 0.0 } else { level };
        
        // Mapear -1.0..1.0 a 0..4 (5 niveles)
        let pos = ((filtered_level + 1.0) * (height as f32 - 1.0) / 2.0) as usize;
        let pos = pos.clamp(0, height - 1);

        for (i, line) in lines.iter_mut().enumerate() {
            if i == pos {
                line.push('●'); // Punto de la onda
            } else if (i as isize - pos as isize).abs() == 1 {
                line.push('·'); // Puntos cercanos más tenues
            } else {
                line.push(' '); // Espacio vacío
            }
        }
    }

    lines
}

// ═══════════════════════════════════════════════════════════════
// LOGGING SYSTEM - Sistema centralizado de logs
// ═══════════════════════════════════════════════════════════════

/// Agregar log al sistema y opcionalmente imprimir a stderr
fn log_message(logs: &Arc<Mutex<Vec<String>>>, level: &str, message: String, print: bool) {
    let timestamp = chrono::Local::now().format("%H:%M:%S");
    let log_line = format!("[{}] {} {}", timestamp, level, message);
    
    if print {
        eprintln!("{}", log_line);
    }
    
    if let Ok(mut logs) = logs.lock() {
        logs.push(log_line);
        // Mantener solo los últimos 100 logs
        if logs.len() > 100 {
            logs.remove(0);
        }
    }
}

fn main() -> Result<(), io::Error> {
    let config = Config::load();

    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let audio_levels = Arc::new(Mutex::new(Vec::new()));
    let system_logs = Arc::new(Mutex::new(Vec::new()));
    start_audio_capture(Arc::clone(&audio_levels));

    let mut app = App {
        state: RecorderState::Idle,
        selected: 0,
        mode: AppMode::Normal,
        recording_mode: RecordingMode::Video,
        config,
        audio_levels,
        system_logs: Arc::clone(&system_logs),
        show_statistics: true,
        show_audio_config: true,
        show_file_info: true,
        show_system_logs: true,
    };

    loop {
        let videos = list_videos(&app.config);
        if app.selected >= videos.len() && !videos.is_empty() {
            app.selected = videos.len() - 1;
        }

        terminal.draw(|f| {
            let size = f.area();

            // Layout diferente según modo
            match &app.mode {
                AppMode::Config { .. } => {
                    // Layout para menú de configuración
                    let config_area = Layout::default()
                        .direction(Direction::Vertical)
                        .margin(2)
                        .constraints([
                            Constraint::Length(8),  // Banner
                            Constraint::Min(10),    // Config options
                            Constraint::Length(3),  // Help
                        ])
                        .split(size);

                    // Banner
                    let banner_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                        .split(config_area[0]);

                    let cyborg_paragraph = Paragraph::new(BANNER_CYBORG)
                        .style(Style::default().fg(Color::Rgb(255, 255, 255)).add_modifier(Modifier::BOLD))
                        .alignment(Alignment::Right);
                    f.render_widget(cyborg_paragraph, banner_layout[0]);

                    let rec_paragraph = Paragraph::new(BANNER_REC)
                        .style(Style::default().fg(Color::Rgb(255, 0, 0)).add_modifier(Modifier::BOLD))
                        .alignment(Alignment::Left);
                    f.render_widget(rec_paragraph, banner_layout[1]);

                    // Config options
                    if let AppMode::Config { selected_option } = &app.mode {
                        let mic_name = if let Some(mic) = &app.config.selected_microphone {
                            if mic.contains("Fifine") {
                                "Fifine USB"
                            } else if mic.contains("Mic1") {
                                "Internal Mic 1"
                            } else if mic.contains("Mic2") {
                                "Internal Mic 2"
                            } else {
                                "Custom"
                            }
                        } else {
                            "Auto-detect"
                        };
                        
                        let options = [
                            format!("Audio Source: {}", app.config.audio_source.as_str()),
                            format!("Microphone: {} [Press Space to select]", mic_name),
                            format!("Video Directory: {}", app.config.video_dir),
                            format!("FPS: {}", app.config.fps),
                            format!("Quality: {}", app.config.quality),
                        ];

                        let config_items: Vec<ListItem> = options
                            .iter()
                            .enumerate()
                            .map(|(i, opt)| {
                                let icon = if i == *selected_option { "▶" } else { " " };
                                let style = if i == *selected_option {
                                    Style::default()
                                        .fg(Color::Rgb(255, 165, 0))
                                        .add_modifier(Modifier::BOLD)
                                } else {
                                    Style::default().fg(Color::Rgb(150, 150, 150))
                                };
                                ListItem::new(format!(" {}  {}", icon, opt)).style(style)
                            })
                            .collect();

                        let config_list = List::new(config_items).block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded)
                                .title(" ┣━ CONFIGURATION ")
                                .padding(Padding::new(2, 2, 1, 1)),
                        );
                        f.render_widget(config_list, config_area[1]);
                    }

                    // Help
                    let help = " [↑↓]Navigate [←→]Change [Space]Select Mic [Enter]Save [Esc]Cancel ";
                    let help_paragraph = Paragraph::new(help)
                        .style(Style::default().fg(Color::Rgb(120, 120, 120)))
                        .alignment(Alignment::Center)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded),
                        );
                    f.render_widget(help_paragraph, config_area[2]);
                }
                AppMode::SelectMicrophone { selected_index, microphones } => {
                    // Layout para selector de micrófono
                    let mic_area = Layout::default()
                        .direction(Direction::Vertical)
                        .margin(2)
                        .constraints([
                            Constraint::Length(8),  // Banner
                            Constraint::Min(10),    // Mic list
                            Constraint::Length(3),  // Help
                        ])
                        .split(size);

                    // Banner
                    let banner_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                        .split(mic_area[0]);

                    let cyborg_paragraph = Paragraph::new(BANNER_CYBORG)
                        .style(Style::default().fg(Color::Rgb(255, 255, 255)).add_modifier(Modifier::BOLD))
                        .alignment(Alignment::Right);
                    f.render_widget(cyborg_paragraph, banner_layout[0]);

                    let rec_paragraph = Paragraph::new(BANNER_REC)
                        .style(Style::default().fg(Color::Rgb(255, 0, 0)).add_modifier(Modifier::BOLD))
                        .alignment(Alignment::Left);
                    f.render_widget(rec_paragraph, banner_layout[1]);

                    // Mic list
                    let mic_items: Vec<ListItem> = microphones
                        .iter()
                        .enumerate()
                        .map(|(i, (_, name))| {
                            let icon = if i == *selected_index { "▶" } else { " " };
                            let style = if i == *selected_index {
                                Style::default()
                                    .fg(Color::Rgb(255, 165, 0))
                                    .add_modifier(Modifier::BOLD)
                            } else {
                                Style::default().fg(Color::Rgb(150, 150, 150))
                            };
                            ListItem::new(format!(" {}  {}", icon, name)).style(style)
                        })
                        .collect();

                    let mic_list = List::new(mic_items).block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" ┣━ SELECT MICROPHONE ")
                            .padding(Padding::new(2, 2, 1, 1)),
                    );
                    f.render_widget(mic_list, mic_area[1]);

                    // Help
                    let help = " [↑↓]Navigate [Enter]Select [Esc]Cancel ";
                    let help_paragraph = Paragraph::new(help)
                        .style(Style::default().fg(Color::Rgb(120, 120, 120)))
                        .alignment(Alignment::Center)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded),
                        );
                    f.render_widget(help_paragraph, mic_area[2]);
                }
                _ => {
                    // Layout normal
                    let main_area = Layout::default()
                        .direction(Direction::Vertical)
                        .margin(1)
                        .constraints([
                            Constraint::Length(8),  // Banner
                            Constraint::Length(7),  // Audio waveform
                            Constraint::Length(3),  // Progress bar
                            Constraint::Min(8),     // Content
                            Constraint::Length(3),  // Help
                        ])
                        .split(size);

                    let rec_color = match &app.state {
                        RecorderState::Idle => Color::Rgb(
                            app.config.theme.secondary_color.0,
                            app.config.theme.secondary_color.1,
                            app.config.theme.secondary_color.2,
                        ),
                        RecorderState::Recording { start, .. } => {
                            let elapsed_millis = start.elapsed().as_millis();
                            let cycle = (elapsed_millis / 300) % 3;
                            match cycle {
                                0 => Color::Rgb(255, 0, 0),
                                1 => Color::Rgb(255, 50, 50),
                                _ => Color::Rgb(200, 0, 0),
                            }
                        }
                    };

                    let banner_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                        .split(main_area[0]);

                    let cyborg_paragraph = Paragraph::new(BANNER_CYBORG)
                        .style(Style::default().fg(Color::Rgb(255, 255, 255)).add_modifier(Modifier::BOLD))
                        .alignment(Alignment::Right);
                    f.render_widget(cyborg_paragraph, banner_layout[0]);

                    let rec_paragraph = Paragraph::new(BANNER_REC)
                        .style(Style::default().fg(rec_color).add_modifier(Modifier::BOLD))
                        .alignment(Alignment::Left);
                    f.render_widget(rec_paragraph, banner_layout[1]);

                    // Audio waveform
                    let levels = app.audio_levels.lock().unwrap();
                    let waveform_lines = render_audio_waveform(&levels);
                    drop(levels);

                    // Información del audio actual
                    let audio_info = match app.config.audio_source {
                        AudioSource::Microphone => {
                            if let Some(mic) = &app.config.selected_microphone {
                                let short_name = if mic.contains("usb") && mic.contains("Fifine") {
                                    "Fifine USB"
                                } else if mic.contains("Mic1") {
                                    "Internal Mic 1"
                                } else if mic.contains("Mic2") {
                                    "Internal Mic 2"
                                } else {
                                    "Microphone"
                                };
                                format!("Source: {} | Device: {}", app.config.audio_source.as_str(), short_name)
                            } else {
                                format!("Source: {} | Device: Auto-detect", app.config.audio_source.as_str())
                            }
                        }
                        AudioSource::System => {
                            format!("Source: {} | Device: Speaker Monitor", app.config.audio_source.as_str())
                        }
                        AudioSource::Both => {
                            format!("Source: {} | Mixed Audio", app.config.audio_source.as_str())
                        }
                    };

                    let mut waveform_text = format!(" AUDIO INPUT  [{}]\n", audio_info);
                    for line in waveform_lines {
                        waveform_text.push_str(&format!(" {}\n", line));
                    }

                    let audio_paragraph = Paragraph::new(waveform_text)
                        .style(Style::default().fg(Color::Rgb(100, 200, 100)))
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_style(Style::default().fg(Color::Rgb(80, 80, 80)))
                                .border_type(BorderType::Rounded),
                        );
                    f.render_widget(audio_paragraph, main_area[1]);

                    // Progress bar
                    let (status_text, status_color, extra_line) = match &app.state {
                        RecorderState::Idle => (
                            format!(" ● IDLE - Mode: {}", app.recording_mode.as_str()),
                            Color::Rgb(100, 100, 100),
                            String::new(),
                        ),
                        RecorderState::Recording { start, mode, .. } => {
                            let elapsed = start.elapsed();
                            let secs = elapsed.as_secs();
                            let time_str = format!(
                                " ◉ REC [{}]  {:02}:{:02}:{:02}",
                                mode.as_str(),
                                secs / 3600,
                                (secs / 60) % 60,
                                secs % 60
                            );

                            let bar_width = 30;
                            const MAX_RECORDING_TIME: u64 = 3600;
                            let progress_ratio = (secs as f64 / MAX_RECORDING_TIME as f64).min(1.0);
                            let filled_blocks = (progress_ratio * bar_width as f64) as usize;

                            let mut bar = String::from("[");
                            for i in 0..bar_width {
                                if i < filled_blocks {
                                    bar.push('█');
                                } else if i == filled_blocks && filled_blocks < bar_width {
                                    bar.push('▓');
                                } else {
                                    bar.push('░');
                                }
                            }
                            bar.push(']');
                            bar.push_str(&format!(" {:.0}%", progress_ratio * 100.0));

                            (time_str, Color::Rgb(255, 0, 0), bar)
                        }
                    };

                    let status_content = if extra_line.is_empty() {
                        status_text
                    } else {
                        format!("{}\n {}", status_text, extra_line)
                    };

                    let status_paragraph = Paragraph::new(status_content)
                        .style(Style::default().fg(status_color).add_modifier(Modifier::BOLD))
                        .alignment(Alignment::Center)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_style(Style::default().fg(Color::Rgb(80, 80, 80)))
                                .border_type(BorderType::Double),
                        );
                    f.render_widget(status_paragraph, main_area[2]);

                    // Content area
                    let content_layout = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
                        .split(main_area[3]);

                    let video_items: Vec<ListItem> = if videos.is_empty() {
                        vec![ListItem::new("  ∅ No recordings found")
                            .style(Style::default().fg(Color::Rgb(100, 100, 100)))]
                    } else {
                        videos
                            .iter()
                            .enumerate()
                            .map(|(i, v)| {
                                let icon = if i == app.selected { "▶" } else { "▷" };
                                let size_str = format_size(v.size);
                                let size_warning = if v.size > 1_000_000_000 { " ⚠" } else { "" };
                                let file_type = if v.name.ends_with(".mp3") { "[AUDIO]" } else { "[VIDEO]" };

                                let line1 = format!(" {} {} {}", icon, file_type, v.name);
                                let line2 = format!("    ├─ {} │ {}{}", v.duration, size_str, size_warning);

                                let style = if i == app.selected {
                                    Style::default()
                                        .fg(Color::Rgb(
                                            app.config.theme.primary_color.0,
                                            app.config.theme.primary_color.1,
                                            app.config.theme.primary_color.2,
                                        ))
                                        .add_modifier(Modifier::BOLD)
                                } else {
                                    Style::default().fg(Color::Rgb(
                                        app.config.theme.text_color.0,
                                        app.config.theme.text_color.1,
                                        app.config.theme.text_color.2,
                                    ))
                                };

                                ListItem::new(format!("{}\n{}", line1, line2)).style(style)
                            })
                            .collect()
                    };

                    let video_list = List::new(video_items).block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .title(" ┣━ Recent Recordings ")
                            .padding(Padding::new(1, 1, 0, 0)),
                    );
                    f.render_widget(video_list, content_layout[0]);

                    // Statistics - Construir dinámicamente según paneles activos
                    let total_videos = videos.len();
                    let total_size: u64 = videos.iter().map(|v| v.size).sum();
                    let total_size_str = format_size(total_size);

                    let mut stats_sections = Vec::new();

                    // Sección STATISTICS (siempre visible)
                    if app.show_statistics {
                        stats_sections.push(format!(
                            r#" ┏━━━━━━━━━━━━━━━━━━━━━━━┓
 ┃   STATISTICS         ┃
 ┗━━━━━━━━━━━━━━━━━━━━━━━┛
 
 Total Files: {}
 Total Size: {}
"#,
                            total_videos, total_size_str
                        ));
                    }

                    // Sección AUDIO CONFIG
                    if app.show_audio_config {
                        stats_sections.push(format!(
                            r#" ┌─────────────────────┐
 │ Audio Config        │
 ├─────────────────────┤
 │ Source: {}
 └─────────────────────┘
"#,
                            app.config.audio_source.as_str()
                        ));
                    }

                    // Sección FILE INFO
                    if app.show_file_info {
                        let file_info_content = if !videos.is_empty() && app.selected < videos.len() {
                            let v = &videos[app.selected];
                            format!(
                                " │ Name: {}...\n │ Size: {}\n │ Duration: {}",
                                v.name.chars().take(12).collect::<String>(),
                                format_size(v.size),
                                v.duration
                            )
                        } else {
                            " │ No selection\n │ \n │ ".to_string()
                        };

                        stats_sections.push(format!(
                            r#" ┌─────────────────────┐
 │ File Info           │
 ├─────────────────────┤
{}
 └─────────────────────┘
"#,
                            file_info_content
                        ));
                    }

                    // Sección SYSTEM LOGS (NUEVA)
                    if app.show_system_logs {
                        let logs = app.system_logs.lock().unwrap();
                        let log_content = if logs.is_empty() {
                            " │ No logs yet".to_string()
                        } else {
                            // Mostrar los últimos 5 logs
                            logs.iter()
                                .rev()
                                .take(5)
                                .rev()
                                .map(|log| {
                                    if log.len() > 25 {
                                        format!(" │ {}...", &log[..22])
                                    } else {
                                        format!(" │ {}", log)
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join("\n")
                        };

                        stats_sections.push(format!(
                            r#" ┌─────────────────────┐
 │ System Logs         │
 ├─────────────────────┤
{}
 └─────────────────────┘
"#,
                            log_content
                        ));
                    }

                    let stats_text = stats_sections.join("\n");

                    let stats_paragraph = Paragraph::new(stats_text)
                        .style(Style::default().fg(Color::Rgb(150, 150, 150)))
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded)
                                .title(" ┣━ Info "),
                        );
                    f.render_widget(stats_paragraph, content_layout[1]);

                    // Help bar
                    let help = match &app.mode {
                        AppMode::Normal => {
                            " [g]Rec [s]Stop [m]Mode [c]Config [1-4]Panels [d]Del [r]Rename [o]Folder [Enter]Play [q]Quit "
                        }
                        AppMode::ConfirmDelete => " [y]Confirm Delete  [n]Cancel ",
                        AppMode::Renaming { input } => {
                            &format!(" New name: {} | [Enter]Confirm [Esc]Cancel ", input)
                        }
                        _ => "",
                    };

                    let help_paragraph = Paragraph::new(help)
                        .style(Style::default().fg(Color::Rgb(120, 120, 120)))
                        .alignment(Alignment::Center)
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded),
                        );
                    f.render_widget(help_paragraph, main_area[4]);
                }
            }
        })?;

        let timeout = Duration::from_millis(30);
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
        {
            match &mut app.mode {
                AppMode::Normal => match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('c') => {
                        app.mode = AppMode::Config { selected_option: 0 };
                    }
                    KeyCode::Char('g') => {
                        if let RecorderState::Idle = app.state {
                            match app.recording_mode {
                                RecordingMode::Video => {
                                    if let Ok(output) = Command::new("slurp").output()
                                        && !output.stdout.is_empty()
                                    {
                                        let region = String::from_utf8_lossy(&output.stdout).trim().to_string();
                                        if !region.is_empty() {
                                            let filename = format!(
                                                "{}/captura-{}.mp4",
                                                app.config.video_dir,
                                                chrono::Local::now().format("%Y%m%d-%H%M%S")
                                            );

                                            // Obtener args de audio (con validación)
                                            match get_audio_args_for_recording(
                                                app.config.audio_source,
                                                app.config.selected_microphone.as_deref()
                                            ) {
                                                Ok(audio_args) => {
                                                    let mut args = vec!["-g", &region, "-f", &filename];
                                                    let audio_strings: Vec<String> = audio_args;
                                                    let audio_refs: Vec<&str> = audio_strings.iter().map(|s| s.as_str()).collect();
                                                    args.extend(audio_refs);

                                                    // Log del comando para debugging
                                                    log_message(
                                                        &app.system_logs,
                                                        "DEBUG",
                                                        format!("wf-recorder command: wf-recorder {}", args.join(" ")),
                                                        true
                                                    );

                                                    if let Ok(child) = Command::new("wf-recorder")
                                                        .args(&args)
                                                        .stdout(Stdio::null())
                                                        .stderr(Stdio::null())
                                                        .spawn()
                                                    {
                                                        app.state = RecorderState::Recording {
                                                            start: Instant::now(),
                                                            child,
                                                            mode: RecordingMode::Video,
                                                        };
                                                    }
                                                }
                                                Err(e) => {
                                                    log_message(
                                                        &app.system_logs,
                                                        "ERROR",
                                                        format!("Failed to get audio device: {}", e),
                                                        true
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                                RecordingMode::AudioOnly => {
                                    let filename = format!(
                                        "{}/audio-{}.mp3",
                                        app.config.video_dir,
                                        chrono::Local::now().format("%Y%m%d-%H%M%S")
                                    );

                                    match get_audio_device_for_parecord(
                                        app.config.audio_source,
                                        app.config.selected_microphone.as_deref()
                                    ) {
                                        Ok(device_arg) => {
                                            let cmd = format!(
                                                "parecord {} --format=s16le --rate=44100 --channels=2 | lame -r -s 44.1 -b 192 - {}",
                                                device_arg, filename
                                            );

                                            // Log del comando para debugging
                                            log_message(
                                                &app.system_logs,
                                                "DEBUG",
                                                format!("parecord command: {}", cmd),
                                                true
                                            );

                                            if let Ok(child) = Command::new("sh")
                                                .args(["-c", &cmd])
                                                .stdout(Stdio::null())
                                                .stderr(Stdio::null())
                                                .spawn()
                                            {
                                                app.state = RecorderState::Recording {
                                                    start: Instant::now(),
                                                    child,
                                                    mode: RecordingMode::AudioOnly,
                                                };
                                            }
                                        }
                                        Err(e) => {
                                            log_message(
                                                &app.system_logs,
                                                "ERROR",
                                                format!("Failed to get audio device: {}", e),
                                                true
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    KeyCode::Char('s') => {
                        if let RecorderState::Recording { child, .. } = &mut app.state {
                            use libc;
                            let pid = child.id() as i32;
                            let _ = unsafe { libc::kill(pid, libc::SIGINT) };
                            app.state = RecorderState::Idle;
                        }
                    }
                    KeyCode::Char('m') => {
                        app.recording_mode = match app.recording_mode {
                            RecordingMode::Video => RecordingMode::AudioOnly,
                            RecordingMode::AudioOnly => RecordingMode::Video,
                        };
                    }
                    KeyCode::Char('d') => {
                        if !videos.is_empty() && app.selected < videos.len() {
                            app.mode = AppMode::ConfirmDelete;
                        }
                    }
                    KeyCode::Char('r') => {
                        if !videos.is_empty() && app.selected < videos.len() {
                            let current_name = &videos[app.selected].name;
                            let base_name = current_name
                                .strip_suffix(".mp4")
                                .or_else(|| current_name.strip_suffix(".mp3"))
                                .unwrap_or(current_name);
                            app.mode = AppMode::Renaming {
                                input: base_name.to_string(),
                            };
                        }
                    }
                    KeyCode::Char('o') => {
                        let _ = Command::new("xdg-open").arg(&app.config.video_dir).spawn();
                    }
                    KeyCode::Up => {
                        if app.selected > 0 {
                            app.selected -= 1;
                        }
                    }
                    KeyCode::Down => {
                        if app.selected + 1 < videos.len() {
                            app.selected += 1;
                        }
                    }
                    KeyCode::Enter => {
                        if let Some(video) = videos.get(app.selected) {
                            let path = format!("{}/{}", app.config.video_dir, video.name);
                            let _ = Command::new("mpv").arg(&path).spawn();
                        }
                    }
                    KeyCode::Char('1') => {
                        app.show_statistics = !app.show_statistics;
                    }
                    KeyCode::Char('2') => {
                        app.show_audio_config = !app.show_audio_config;
                    }
                    KeyCode::Char('3') => {
                        app.show_file_info = !app.show_file_info;
                    }
                    KeyCode::Char('4') => {
                        app.show_system_logs = !app.show_system_logs;
                    }
                    _ => {}
                },
                AppMode::Config { selected_option } => match key.code {
                    KeyCode::Esc => {
                        app.mode = AppMode::Normal;
                    }
                    KeyCode::Enter => {
                        let _ = app.config.save();
                        app.mode = AppMode::Normal;
                    }
                    KeyCode::Up => {
                        if *selected_option > 0 {
                            *selected_option -= 1;
                        }
                    }
                    KeyCode::Down => {
                        if *selected_option < 4 {  // Ahora tenemos 5 opciones (0-4)
                            *selected_option += 1;
                        }
                    }
                    KeyCode::Char(' ') => {
                        // Tecla Space: abrir selector de micrófono
                        if *selected_option == 1 {
                            let microphones = list_microphones();
                            if !microphones.is_empty() {
                                app.mode = AppMode::SelectMicrophone {
                                    selected_index: 0,
                                    microphones,
                                };
                            }
                        }
                    }
                    KeyCode::Left => {
                        match *selected_option {
                            0 => app.config.audio_source = app.config.audio_source.prev(),
                            1 => {} // Microphone selection usa Space
                            2 => {} // Video dir no se cambia con flechas
                            3 => {
                                if app.config.fps > 15 {
                                    app.config.fps -= 5;
                                }
                            }
                            4 => {
                                app.config.quality = match app.config.quality.as_str() {
                                    "high" => "medium".to_string(),
                                    "medium" => "low".to_string(),
                                    _ => "low".to_string(),
                                };
                            }
                            _ => {}
                        }
                    }
                    KeyCode::Right => {
                        match *selected_option {
                            0 => app.config.audio_source = app.config.audio_source.next(),
                            1 => {} // Microphone selection usa Space
                            2 => {} // Video dir no se cambia con flechas
                            3 => {
                                if app.config.fps < 60 {
                                    app.config.fps += 5;
                                }
                            }
                            4 => {
                                app.config.quality = match app.config.quality.as_str() {
                                    "low" => "medium".to_string(),
                                    "medium" => "high".to_string(),
                                    _ => "high".to_string(),
                                };
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                },
                AppMode::SelectMicrophone { selected_index, microphones } => match key.code {
                    KeyCode::Esc => {
                        app.mode = AppMode::Config { selected_option: 1 };
                    }
                    KeyCode::Enter => {
                        if let Some((device, _)) = microphones.get(*selected_index) {
                            app.config.selected_microphone = Some(device.clone());
                        }
                        app.mode = AppMode::Config { selected_option: 1 };
                    }
                    KeyCode::Up => {
                        if *selected_index > 0 {
                            *selected_index -= 1;
                        }
                    }
                    KeyCode::Down => {
                        if *selected_index < microphones.len() - 1 {
                            *selected_index += 1;
                        }
                    }
                    _ => {}
                },
                AppMode::ConfirmDelete => match key.code {
                    KeyCode::Char('y') => {
                        if let Some(video) = videos.get(app.selected) {
                            let _ = delete_video(&app.config, &video.name);
                        }
                        app.mode = AppMode::Normal;
                    }
                    KeyCode::Char('n') | KeyCode::Esc => {
                        app.mode = AppMode::Normal;
                    }
                    _ => {}
                },
                AppMode::Renaming { input } => match key.code {
                    KeyCode::Enter => {
                        if let Some(video) = videos.get(app.selected) {
                            let _ = rename_video(&app.config, &video.name, input);
                        }
                        app.mode = AppMode::Normal;
                    }
                    KeyCode::Esc => {
                        app.mode = AppMode::Normal;
                    }
                    KeyCode::Char(c) => {
                        input.push(c);
                    }
                    KeyCode::Backspace => {
                        input.pop();
                    }
                    _ => {}
                },
            }
        }
    }

    terminal::disable_raw_mode()?;
    execute!(io::stdout(), terminal::LeaveAlternateScreen)?;
    Ok(())
}
