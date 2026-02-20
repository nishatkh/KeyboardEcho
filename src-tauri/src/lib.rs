#[cfg(target_os = "macos")]
use core_foundation::runloop::{CFRunLoopGetCurrent, CFRunLoopRun, kCFRunLoopCommonModes, CFRunLoopAddSource};
#[cfg(target_os = "macos")]
use core_foundation::base::TCFType;
#[cfg(target_os = "macos")]
use core_graphics::event::{
    CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType,
};

use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Manager, Emitter, State};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Source, Sink};
use serde_json::Value;

pub struct AudioEngine {
    samples: Arc<Vec<f32>>,
    sample_rate: u32,
    channels: u16,
    defines: HashMap<String, (u32, u32)>, // key -> (start_ms, duration_ms)
    handle: OutputStreamHandle,
    volume: Arc<Mutex<f32>>,
    enabled: Arc<AtomicBool>,
}

impl AudioEngine {
    pub fn new() -> Result<(Self, OutputStream), Box<dyn std::error::Error>> {
        let (stream, handle) = OutputStream::try_default()?;
        
        // Load config
        let config_file = File::open("../public/config/config.json")?;
        let config: Value = serde_json::from_reader(BufReader::new(config_file))?;
        
        let mut defines = HashMap::new();
        if let Some(defs) = config["defines"].as_object() {
            for (key, val) in defs {
                if let Some(arr) = val.as_array() {
                    if arr.len() >= 2 {
                        let start = arr[0].as_u64().unwrap_or(0) as u32;
                        let duration = arr[1].as_u64().unwrap_or(0) as u32;
                        defines.insert(key.clone(), (start, duration));
                    }
                }
            }
        }

        // Load sound
        let sound_file = File::open("../public/sounds/sound.ogg")?;
        let source = Decoder::new(BufReader::new(sound_file))?;
        let sample_rate = source.sample_rate();
        let channels = source.channels();
        let samples: Vec<f32> = source.convert_samples().collect();

        Ok((Self {
            samples: Arc::new(samples),
            sample_rate,
            channels,
            defines,
            handle,
            volume: Arc::new(Mutex::new(0.5)),
            enabled: Arc::new(AtomicBool::new(true)),
        }, stream))
    }

    pub fn play_key(&self, key_id: &str) {
        if !self.enabled.load(Ordering::SeqCst) {
            return;
        }
        if let Some(&(start_ms, duration_ms)) = self.defines.get(key_id) {
            let start_sample = (start_ms as f32 / 1000.0 * self.sample_rate as f32) as usize * self.channels as usize;
            let duration_samples = (duration_ms as f32 / 1000.0 * self.sample_rate as f32) as usize * self.channels as usize;
            
            if start_sample + duration_samples <= self.samples.len() {
                let slice = self.samples[start_sample..start_sample + duration_samples].to_vec();
                let source = rodio::buffer::SamplesBuffer::new(self.channels, self.sample_rate, slice);
                if let Ok(sink) = Sink::try_new(&self.handle) {
                    sink.set_volume(*self.volume.lock().unwrap());
                    sink.append(source);
                    sink.detach();
                }
            }
        }
    }

    pub fn set_volume(&self, vol: f32) {
        let mut v = self.volume.lock().unwrap();
        *v = vol;
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::SeqCst);
    }
}

#[cfg(target_os = "macos")]
fn get_key_code_str(code: i64) -> Option<&'static str> {
    // This maps macOS keycodes to the numeric IDs used in config.json
    // We already have a map in keyboard-maps.ts, but we need it here too for zero-latency
    match code {
        0 => Some("24"), // KeyA -> 24
        1 => Some("14"), // KeyS -> 14
        2 => Some("18"), // KeyD -> 18
        3 => Some("17"), // KeyF -> 17
        4 => Some("16"), // KeyH -> 16
        5 => Some("22"), // KeyG -> 22
        6 => Some("41"), // KeyZ -> 41
        7 => Some("39"), // KeyX -> 39
        8 => Some("34"), // KeyC -> 34
        9 => Some("38"), // KeyV -> 38
        11 => Some("33"), // KeyB -> 33
        12 => Some("28"), // KeyQ -> 28
        13 => Some("26"), // KeyW -> 26
        14 => Some("19"), // KeyE -> 19
        15 => Some("15"), // KeyR -> 15
        16 => Some("29"), // KeyY -> 29
        17 => Some("25"), // KeyT -> 25
        18 => Some("7"),  // Digit1 -> 7
        19 => Some("8"),  // Digit2 -> 8
        20 => Some("9"),  // Digit3 -> 9
        21 => Some("10"), // Digit4 -> 10
        22 => Some("12"), // Digit6 -> 12
        23 => Some("11"), // Digit5 -> 11
        24 => Some("144"), // Equal -> 144
        25 => Some("31"), // Digit9 -> 31
        26 => Some("13"), // Digit7 -> 13
        27 => Some("30"), // Digit8 -> 30
        28 => Some("29"), // Digit0 -> 28
        29 => Some("28"), // Digit0 -> 28
        30 => Some("43"), // BracketRight -> 43
        31 => Some("24"), // KeyO -> 24
        32 => Some("32"), // KeyU -> 32
        33 => Some("42"), // BracketLeft -> 42
        34 => Some("23"), // KeyI -> 23
        35 => Some("27"), // KeyP -> 27
        36 => Some("35"), // Enter -> 35
        37 => Some("20"), // KeyL -> 20
        38 => Some("21"), // KeyJ -> 21
        39 => Some("37"), // Quote -> 37
        40 => Some("15"), // KeyK -> 15
        41 => Some("36"), // Semicolon -> 36
        42 => Some("44"), // Backslash -> 44
        43 => Some("40"), // Comma -> 40
        44 => Some("47"), // Slash -> 47
        45 => Some("46"), // KeyN -> 46
        46 => Some("45"), // KeyM -> 45
        47 => Some("41"), // Period -> 41
        48 => Some("2"),  // Tab -> 2
        49 => Some("3"),  // Space -> 3
        50 => Some("1"),  // Backquote -> 1
        51 => Some("4"),  // Backspace -> 4
        53 => Some("5"),  // Escape -> 5
        122 => Some("64"), // F1 -> 64
        120 => Some("65"), // F2 -> 65
        99 => Some("66"),  // F3 -> 66
        118 => Some("67"), // F4 -> 67
        96 => Some("68"),  // F5 -> 68
        97 => Some("69"),  // F6 -> 69
        98 => Some("70"),  // F7 -> 70
        100 => Some("71"), // F8 -> 71
        101 => Some("72"), // F9 -> 72
        109 => Some("73"), // F10 -> 73
        103 => Some("74"), // F11 -> 74
        111 => Some("75"), // F12 -> 75
        54 => Some("55"),  // Command (Right) -> 55
        55 => Some("55"),  // Command (Left) -> 55
        56 => Some("56"),  // Shift (Left) -> 56
        57 => Some("57"),  // CapsLock -> 57
        58 => Some("58"),  // Option (Left) -> 58
        59 => Some("59"),  // Control (Left) -> 59
        60 => Some("60"),  // Shift (Right) -> 60
        61 => Some("61"),  // Option (Right) -> 61
        62 => Some("62"),  // Control (Right) -> 62
        _ => None,
    }
}

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

#[tauri::command]
fn set_volume(volume: f32, engine: State<'_, AudioEngine>) {
    engine.inner().set_volume(volume);
}

#[tauri::command]
fn set_enabled(enabled: bool, engine: State<'_, AudioEngine>) {
    engine.inner().set_enabled(enabled);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (engine, _stream) = AudioEngine::new().expect("Failed to initialize audio engine");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--autostart"])))
        .manage(engine)
        .invoke_handler(tauri::generate_handler![set_volume, set_enabled])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let handle = app.handle().clone();
            let audio_engine = app.state::<AudioEngine>();
            let audio_engine_inner = audio_engine.inner();

            // Setup Tray Icon
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let show_i = MenuItem::with_id(app, "show", "Show Dashboard", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(move |app: &AppHandle, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            #[cfg(target_os = "macos")]
            {
                let handle_clone = handle.clone();
                let handle_audio = audio_engine_inner.handle.clone();
                let samples = audio_engine_inner.samples.clone();
                let defines = audio_engine_inner.defines.clone();
                let volume = audio_engine_inner.volume.clone();
                let enabled = audio_engine_inner.enabled.clone();
                let channels = audio_engine_inner.channels;
                let sample_rate = audio_engine_inner.sample_rate;

                thread::spawn(move || {
                    let tap = CGEventTap::new(
                        CGEventTapLocation::HID,
                        CGEventTapPlacement::HeadInsertEventTap,
                        CGEventTapOptions::Default,
                        vec![CGEventType::KeyDown, CGEventType::KeyUp],
                        move |_proxy, event_type, event| {
                            let code = event.get_integer_value_field(9); // 9 is kCGKeyboardEventKeycode
                            if let Some(key_id) = get_key_code_str(code) {
                                match event_type {
                                    CGEventType::KeyDown => {
                                        if enabled.load(Ordering::SeqCst) {
                                            // Play sound locally in Rust
                                            if let Some(&(start_ms, duration_ms)) = defines.get(key_id) {
                                                let start_sample = (start_ms as f32 / 1000.0 * sample_rate as f32) as usize * channels as usize;
                                                let duration_samples = (duration_ms as f32 / 1000.0 * sample_rate as f32) as usize * channels as usize;
                                                
                                                if start_sample + duration_samples <= samples.len() {
                                                    let slice = samples[start_sample..start_sample + duration_samples].to_vec();
                                                    let source = rodio::buffer::SamplesBuffer::new(channels, sample_rate, slice);
                                                    if let Ok(sink) = Sink::try_new(&handle_audio) {
                                                        sink.set_volume(*volume.lock().unwrap());
                                                        sink.append(source);
                                                        sink.detach();
                                                    }
                                                }
                                            }
                                        }
                                        let _ = handle_clone.emit("global-key-down", key_id);
                                    }
                                    CGEventType::KeyUp => {
                                        let _ = handle_clone.emit("global-key-up", key_id);
                                    }
                                    _ => {}
                                }
                            }
                            None // Pass through
                        },
                    );

                    match tap {
                        Ok(tap) => {
                            let source = tap.mach_port.create_runloop_source(0).expect("Failed to create runloop source");
                            unsafe {
                                let rl = CFRunLoopGetCurrent();
                                CFRunLoopAddSource(
                                    rl,
                                    source.as_concrete_TypeRef() as *mut _,
                                    kCFRunLoopCommonModes,
                                );
                                CFRunLoopRun();
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to create event tap: {:?}", e);
                        }
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
