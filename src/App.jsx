import { useState } from 'react';
import AudioControls from './components/AudioControls';
import TranscriptionDisplay from './components/TranscriptionDisplay';
import StatusIndicator from './components/StatusIndicator';
import useVoiceToText from './hooks/useVoiceToText';
import './App.css';

function App() {
  const [apiKey, setApiKey] = useState('');
  const [showApiKeyInput, setShowApiKeyInput] = useState(true);
  
  const {
    isRecording,
    transcription,
    interimText,
    error,
    connectionStatus,
    audioDevices,
    startRecording,
    stopRecording,
    clearTranscription,
  } = useVoiceToText(apiKey);

  const handleApiKeySubmit = (e) => {
    e.preventDefault();
    if (apiKey.trim()) {
      setShowApiKeyInput(false);
    }
  };

  const handleCopy = () => {
    // Could show a toast notification here
    console.log('Text copied to clipboard');
  };

  const handleDownload = () => {
    // Could show a toast notification here
    console.log('Transcription downloaded');
  };

  if (showApiKeyInput) {
    return (
      <div className="app">
        <div className="api-key-setup">
          <h1>Voice to Text App</h1>
          <p>Enter your Deepgram API key to get started</p>
          
          <form onSubmit={handleApiKeySubmit} className="api-key-form">
            <input
              type="password"
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              placeholder="Enter Deepgram API key..."
              className="api-key-input"
              required
            />
            <button type="submit" className="api-key-submit">
              Start App
            </button>
          </form>
          
          <div className="api-key-help">
            <p>
              Don't have an API key? Get one from{' '}
              <a href="https://deepgram.com" target="_blank" rel="noopener noreferrer">
                Deepgram
              </a>
            </p>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="app">
      <header className="app-header">
        <h1>Voice to Text</h1>
        <button 
          onClick={() => setShowApiKeyInput(true)}
          className="settings-button"
        >
          Settings
        </button>
      </header>

      <main className="app-main">
        <StatusIndicator
          connectionStatus={connectionStatus}
          error={error}
          isRecording={isRecording}
          audioDevices={audioDevices}
        />

        <AudioControls
          isRecording={isRecording}
          onStartRecording={startRecording}
          onStopRecording={stopRecording}
          disabled={connectionStatus !== 'connected' || !!error}
        />

        <TranscriptionDisplay
          transcription={transcription}
          interimText={interimText}
          onCopy={handleCopy}
          onDownload={handleDownload}
        />

        <div className="app-actions">
          <button
            onClick={clearTranscription}
            disabled={!transcription}
            className="clear-button"
          >
            Clear Transcription
          </button>
        </div>
      </main>

      <footer className="app-footer">
        <p>Hold the record button and speak to transcribe your voice to text</p>
      </footer>
    </div>
  );
}

export default App;
