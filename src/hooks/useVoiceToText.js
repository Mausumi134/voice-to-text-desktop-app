import { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';

const useVoiceToText = (apiKey) => {
  const [isRecording, setIsRecording] = useState(false);
  const [transcription, setTranscription] = useState('');
  const [interimText, setInterimText] = useState('');
  const [error, setError] = useState(null);
  const [connectionStatus, setConnectionStatus] = useState('disconnected');
  const [audioDevices, setAudioDevices] = useState([]);

  // Initialize audio system
  useEffect(() => {
    const initializeAudio = async () => {
      try {
        await invoke('initialize_audio');
        const devices = await invoke('get_audio_devices');
        setAudioDevices(devices);
        setConnectionStatus('connected');
        setError(null);
      } catch (err) {
        setError(`Failed to initialize audio: ${err}`);
        setConnectionStatus('disconnected');
      }
    };

    initializeAudio();
  }, []);

  // Listen for transcript events from Tauri
  useEffect(() => {
    let unlisten;
    
    const setupEventListener = async () => {
      const { listen } = await import('@tauri-apps/api/event');
      unlisten = await listen('transcript', (event) => {
        const transcript = event.payload;
        if (transcript && transcript.trim()) {
          setTranscription(prev => prev + (prev ? ' ' : '') + transcript);
          setInterimText('');
        }
      });
    };

    setupEventListener();

    return () => {
      if (unlisten) {
        unlisten();
      }
    };
  }, []);

  const startRecording = useCallback(async () => {
    if (!apiKey) {
      setError('Deepgram API key is required');
      return;
    }

    try {
      setError(null);
      setConnectionStatus('connecting');
      
      await invoke('start_recording', { apiKey });
      setIsRecording(true);
      setConnectionStatus('connected');
    } catch (err) {
      setError(`Failed to start recording: ${err}`);
      setConnectionStatus('disconnected');
      setIsRecording(false);
    }
  }, [apiKey]);

  const stopRecording = useCallback(async () => {
    try {
      await invoke('stop_recording');
      setIsRecording(false);
      setInterimText('');
    } catch (err) {
      setError(`Failed to stop recording: ${err}`);
      setIsRecording(false);
    }
  }, []);

  const clearTranscription = useCallback(() => {
    setTranscription('');
    setInterimText('');
    setError(null);
  }, []);

  return {
    isRecording,
    transcription,
    interimText,
    error,
    connectionStatus,
    audioDevices,
    startRecording,
    stopRecording,
    clearTranscription,
  };
};

export default useVoiceToText;