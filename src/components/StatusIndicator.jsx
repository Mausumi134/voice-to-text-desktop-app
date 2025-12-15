import { AlertCircle, CheckCircle, Wifi, WifiOff } from 'lucide-react';

const StatusIndicator = ({ 
  connectionStatus, 
  error, 
  isRecording, 
  audioDevices 
}) => {
  const getStatusIcon = () => {
    if (error) return <AlertCircle size={16} className="status-error" />;
    if (connectionStatus === 'connected') return <CheckCircle size={16} className="status-success" />;
    if (connectionStatus === 'connecting') return <Wifi size={16} className="status-warning" />;
    return <WifiOff size={16} className="status-error" />;
  };

  const getStatusText = () => {
    if (error) return `Error: ${error}`;
    if (connectionStatus === 'connected') return 'Ready';
    if (connectionStatus === 'connecting') return 'Connecting...';
    return 'Disconnected';
  };

  return (
    <div className="status-indicator">
      <div className="status-row">
        <div className="status-item">
          {getStatusIcon()}
          <span className="status-text">{getStatusText()}</span>
        </div>
        
        {audioDevices && audioDevices.length > 0 && (
          <div className="status-item">
            <span className="device-info">
              Audio Device: {audioDevices[0] || 'Default'}
            </span>
          </div>
        )}
      </div>
      
      {error && (
        <div className="error-details">
          <p>{error}</p>
        </div>
      )}
    </div>
  );
};

export default StatusIndicator;