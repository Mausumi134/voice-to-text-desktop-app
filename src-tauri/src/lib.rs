mod audio;
mod commands;

use commands::{AppState, get_audio_devices, initialize_audio, start_recording, stop_recording, get_transcript, is_recording};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            initialize_audio,
            get_audio_devices,
            start_recording,
            stop_recording,
            get_transcript,
            is_recording
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
