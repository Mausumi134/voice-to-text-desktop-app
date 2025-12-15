import { useEffect, useRef } from 'react';
import { Copy, Download } from 'lucide-react';

const TranscriptionDisplay = ({ transcription, interimText, onCopy, onDownload }) => {
  const textAreaRef = useRef(null);

  useEffect(() => {
    if (textAreaRef.current) {
      textAreaRef.current.scrollTop = textAreaRef.current.scrollHeight;
    }
  }, [transcription, interimText]);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(transcription);
      onCopy?.();
    } catch (err) {
      console.error('Failed to copy text:', err);
    }
  };

  const handleDownload = () => {
    const blob = new Blob([transcription], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `transcription-${new Date().toISOString().slice(0, 19)}.txt`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    onDownload?.();
  };

  const displayText = transcription + (interimText ? ` ${interimText}` : '');

  return (
    <div className="transcription-display">
      <div className="transcription-header">
        <h3>Transcription</h3>
        <div className="transcription-actions">
          <button
            onClick={handleCopy}
            disabled={!transcription}
            title="Copy to clipboard"
            className="action-button"
          >
            <Copy size={16} />
          </button>
          <button
            onClick={handleDownload}
            disabled={!transcription}
            title="Download as text file"
            className="action-button"
          >
            <Download size={16} />
          </button>
        </div>
      </div>
      
      <textarea
        ref={textAreaRef}
        className="transcription-text"
        value={displayText}
        placeholder="Your transcribed text will appear here..."
        readOnly
        rows={10}
      />
      
      {interimText && (
        <div className="interim-indicator">
          <span className="interim-label">Processing...</span>
        </div>
      )}
    </div>
  );
};

export default TranscriptionDisplay;