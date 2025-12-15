use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Stream, StreamConfig, SampleFormat};
use std::sync::{Arc, Mutex};
use std::sync::mpsc;

pub struct AudioCapture {
    device: Device,
    config: StreamConfig,
}

impl AudioCapture {
    pub fn new() -> Result<Self> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow::anyhow!("No input device available"))?;

        let supported_config = device.default_input_config()?;
        
        // Use the device's default configuration to ensure compatibility
        let config = StreamConfig {
            channels: supported_config.channels(),
            sample_rate: supported_config.sample_rate(),
            buffer_size: cpal::BufferSize::Default,
        };

        // Audio configuration detected and configured

        Ok(Self { device, config })
    }

    pub fn start_recording(&self) -> Result<(Stream, mpsc::Receiver<Vec<u8>>)> {
        let (tx, rx) = mpsc::channel();
        
        let tx = Arc::new(Mutex::new(tx));
        let tx_clone = tx.clone();

        let stream = match self.device.default_input_config()?.sample_format() {
            SampleFormat::F32 => {
                self.device.build_input_stream(
                    &self.config,
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        // Convert f32 samples to 16-bit PCM bytes
                        let pcm_data: Vec<i16> = data
                            .iter()
                            .map(|&sample| (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                            .collect();
                        
                        let bytes: Vec<u8> = pcm_data
                            .iter()
                            .flat_map(|&sample| sample.to_le_bytes())
                            .collect();

                        if let Ok(sender) = tx_clone.lock() {
                            let _ = sender.send(bytes);
                        }
                    },
                    |err| eprintln!("Audio stream error: {}", err),
                    None,
                )?
            }
            SampleFormat::I16 => {
                self.device.build_input_stream(
                    &self.config,
                    move |data: &[i16], _: &cpal::InputCallbackInfo| {
                        let bytes: Vec<u8> = data
                            .iter()
                            .flat_map(|&sample| sample.to_le_bytes())
                            .collect();

                        if let Ok(sender) = tx_clone.lock() {
                            let _ = sender.send(bytes);
                        }
                    },
                    |err| eprintln!("Audio stream error: {}", err),
                    None,
                )?
            }
            SampleFormat::U16 => {
                self.device.build_input_stream(
                    &self.config,
                    move |data: &[u16], _: &cpal::InputCallbackInfo| {
                        // Convert u16 to i16 then to bytes
                        let pcm_data: Vec<i16> = data
                            .iter()
                            .map(|&sample| (sample as i32 - 32768) as i16)
                            .collect();
                        
                        let bytes: Vec<u8> = pcm_data
                            .iter()
                            .flat_map(|&sample| sample.to_le_bytes())
                            .collect();

                        if let Ok(sender) = tx_clone.lock() {
                            let _ = sender.send(bytes);
                        }
                    },
                    |err| eprintln!("Audio stream error: {}", err),
                    None,
                )?
            }
            _ => {
                return Err(anyhow::anyhow!("Unsupported sample format"));
            }
        };

        stream.play()?;
        Ok((stream, rx))
    }

    pub fn get_config(&self) -> &StreamConfig {
        &self.config
    }

    pub fn get_available_devices() -> Result<Vec<String>> {
        let host = cpal::default_host();
        let devices: Result<Vec<String>, _> = host
            .input_devices()?
            .map(|device| device.name().map_err(|e| anyhow::anyhow!(e)))
            .collect();
        
        devices
    }
}