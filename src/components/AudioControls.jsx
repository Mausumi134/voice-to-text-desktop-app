import { useState } from 'react';
import { Mic, MicOff, Square } from 'lucide-react';

const AudioControls = ({ isRecording, onStartRecording, onStopRecording, disabled }) => {
  const [isPressed, setIsPressed] = useState(false);

  const handleMouseDown = () => {
    if (!disabled && !isRecording) {
      setIsPressed(true);
      onStartRecording();
    }
  };

  const handleMouseUp = () => {
    if (isPressed && isRecording) {
      setIsPressed(false);
      onStopRecording();
    }
  };

  const handleMouseLeave = () => {
    if (isPressed && isRecording) {
      setIsPressed(false);
      onStopRecording();
    }
  };

  return (
    <div className="audio-controls">
      <button
        className={`record-button ${isRecording ? 'recording' : ''} ${disabled ? 'disabled' : ''}`}
        onMouseDown={handleMouseDown}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseLeave}
        disabled={disabled}
        title={isRecording ? 'Release to stop recording' : 'Hold to record'}
      >
        {isRecording ? (
          <>
            <Square size={24} />
            <span>Recording...</span>
          </>
        ) : (
          <>
            <Mic size={24} />
            <span>Hold to Record</span>
          </>
        )}
      </button>
      
      <div className="recording-indicator">
        {isRecording && (
          <div className="pulse-dot">
            <div className="pulse-ring"></div>
            <div className="pulse-dot-inner"></div>
          </div>
        )}
      </div>
    </div>
  );
};

export default AudioControls;