use anyhow::Result;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::mpsc;
use std::thread;
use tokio_tungstenite::{connect_async, tungstenite::Message, tungstenite::handshake::client::generate_key};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepgramConfig {
    pub model: String,
    pub language: String,
    pub smart_format: bool,
    pub interim_results: bool,
    pub punctuate: bool,
    pub sample_rate: u32,
    pub channels: u16,
    pub encoding: String,
}

impl Default for DeepgramConfig {
    fn default() -> Self {
        Self {
            model: "nova-2".to_string(),
            language: "en-US".to_string(),
            smart_format: true,
            interim_results: true,
            punctuate: true,
            sample_rate: 16000,
            channels: 1,
            encoding: "linear16".to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct DeepgramResponse {
    pub channel: Channel,
    pub is_final: bool,
}

#[derive(Debug, Deserialize)]
pub struct Channel {
    pub alternatives: Vec<Alternative>,
}

#[derive(Debug, Deserialize)]
pub struct Alternative {
    pub transcript: String,
    pub confidence: f64,
}

pub struct DeepgramStream {
    api_key: String,
    config: DeepgramConfig,
}

impl DeepgramStream {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            config: DeepgramConfig::default(),
        }
    }

    pub fn new_with_config(api_key: String, sample_rate: u32, channels: u16) -> Self {
        let mut config = DeepgramConfig::default();
        config.sample_rate = sample_rate;
        config.channels = channels;
        
        Self {
            api_key,
            config,
        }
    }

    pub fn start_streaming(
        &self,
        audio_rx: mpsc::Receiver<Vec<u8>>,
    ) -> Result<mpsc::Receiver<String>> {
        let (transcript_tx, transcript_rx) = mpsc::channel();
        let api_key = self.api_key.clone();
        let config = self.config.clone();

        // Spawn a thread to handle the WebSocket connection
        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                if let Err(e) = Self::run_websocket(api_key, config, audio_rx, transcript_tx).await {
                    eprintln!("Deepgram WebSocket error: {}", e);
                }
            });
        });

        Ok(transcript_rx)
    }

    async fn run_websocket(
        api_key: String,
        config: DeepgramConfig,
        audio_rx: mpsc::Receiver<Vec<u8>>,
        transcript_tx: mpsc::Sender<String>,
    ) -> Result<()> {
        let url = format!(
            "wss://api.deepgram.com/v1/listen?model={}&language={}&smart_format={}&interim_results={}&punctuate={}&sample_rate={}&channels={}&encoding={}",
            config.model,
            config.language,
            config.smart_format,
            config.interim_results,
            config.punctuate,
            config.sample_rate,
            config.channels,
            config.encoding
        );

        // Connecting to Deepgram WebSocket

        // Use connect_async with just the URL and add headers via the connector
        let request = tokio_tungstenite::tungstenite::http::Request::builder()
            .method("GET")
            .uri(&url)
            .header("Host", "api.deepgram.com")
            .header("Upgrade", "websocket")
            .header("Connection", "Upgrade")
            .header("Sec-WebSocket-Key", generate_key())
            .header("Sec-WebSocket-Version", "13")
            .header("Authorization", format!("Token {}", api_key))
            .body(())?;

        let (ws_stream, response) = connect_async(request).await?;
        // Successfully connected to Deepgram
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();

        // Spawn task to handle incoming transcriptions
        let tx_clone = transcript_tx.clone();
        tokio::spawn(async move {
            while let Some(message) = ws_receiver.next().await {
                match message {
                    Ok(Message::Text(text)) => {
                        if let Ok(response) = serde_json::from_str::<DeepgramResponse>(&text) {
                            if let Some(alternative) = response.channel.alternatives.first() {
                                let transcript = alternative.transcript.trim();
                                if !transcript.is_empty() {
                                    let _ = tx_clone.send(transcript.to_string());
                                }
                            }
                        }
                    }
                    Ok(Message::Close(_)) => {
                        // WebSocket connection closed
                        break;
                    }
                    Err(e) => {
                        eprintln!("WebSocket error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }
        });

        // Handle outgoing audio data
        tokio::spawn(async move {
            loop {
                match audio_rx.try_recv() {
                    Ok(audio_data) => {
                        if let Err(e) = ws_sender.send(Message::Binary(audio_data)).await {
                            eprintln!("Failed to send audio data: {}", e);
                            break;
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        // No data available, wait a bit
                        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        // Audio stream ended, close WebSocket
                        let _ = ws_sender.close().await;
                        break;
                    }
                }
            }
        });

        // Keep the connection alive
        tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
        Ok(())
    }
}