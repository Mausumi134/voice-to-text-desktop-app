use crate::audio::{AudioCapture, DeepgramStream};
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Emitter, State};

// Simple state without non-Send types
pub struct AppState {
    pub is_recording: Arc<Mutex<bool>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            is_recording: Arc::new(Mutex::new(false)),
        }
    }
}

#[tauri::command]
pub async fn initialize_audio() -> Result<String, String> {
    match AudioCapture::new() {
        Ok(_) => Ok("Audio initialized successfully".to_string()),
        Err(e) => Err(format!("Failed to initialize audio: {}", e)),
    }
}

#[tauri::command]
pub async fn get_audio_devices() -> Result<Vec<String>, String> {
    AudioCapture::get_available_devices()
        .map_err(|e| format!("Failed to get audio devices: {}", e))
}

#[tauri::command]
pub async fn start_recording(
    app: AppHandle,
    state: State<'_, AppState>,
    api_key: String,
) -> Result<String, String> {
    let mut is_recording = state.is_recording.lock().unwrap();
    if *is_recording {
        return Err("Already recording".to_string());
    }

    *is_recording = true;
    let is_recording_clone = state.is_recording.clone();

    // Spawn a thread to handle audio recording and streaming
    thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            if let Err(e) = run_recording_session(app, is_recording_clone, api_key).await {
                eprintln!("Recording session error: {}", e);
            }
        });
    });

    Ok("Recording started".to_string())
}

async fn run_recording_session(
    app: AppHandle,
    is_recording: Arc<Mutex<bool>>,
    api_key: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Initialize audio capture
    let audio_capture = AudioCapture::new()?;
    let (stream, audio_rx) = audio_capture.start_recording()?;

    // Get the actual audio configuration
    let config = audio_capture.get_config();
    let sample_rate = config.sample_rate.0;
    let channels = config.channels;

    // Initialize Deepgram stream with actual audio config
    let deepgram = DeepgramStream::new_with_config(api_key, sample_rate, channels);
    let transcript_rx = deepgram.start_streaming(audio_rx)?;

    // Keep the stream alive and process transcripts
    while *is_recording.lock().unwrap() {
        match transcript_rx.try_recv() {
            Ok(transcript) => {
                // Emit transcript to frontend
                let _ = app.emit("transcript", transcript);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                // No transcript available, wait a bit
                tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                // Stream disconnected
                break;
            }
        }
    }

    // Clean up
    drop(stream);
    Ok(())
}

#[tauri::command]
pub async fn stop_recording(state: State<'_, AppState>) -> Result<String, String> {
    let mut is_recording = state.is_recording.lock().unwrap();
    if !*is_recording {
        return Err("Not currently recording".to_string());
    }

    *is_recording = false;
    Ok("Recording stopped".to_string())
}

#[tauri::command]
pub async fn get_transcript(_state: State<'_, AppState>) -> Result<Option<String>, String> {
    // Transcripts are now sent via events, so this just returns None
    // The frontend will listen to the "transcript" event instead
    Ok(None)
}

#[tauri::command]
pub async fn is_recording(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(*state.is_recording.lock().unwrap())
}