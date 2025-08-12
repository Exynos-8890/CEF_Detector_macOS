import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

interface AppInfo {
  path: string;
  app_type: string;
  size_mb: number;
  app_name: string;
}

interface TypeStat {
  app_type: string;
  count: number;
  total_size_mb: number;
}

interface ScanResult {
  stats: TypeStat[];
  apps: AppInfo[];
  total_framework_size_mb: number;
  total_apps: number;
  total_size_mb: number;
}

function App() {
  const [scanResult, setScanResult] = useState<ScanResult | null>(null);
  const [isScanning, setIsScanning] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function scanApps() {
    setIsScanning(true);
    setError(null);
    try {
      const result: ScanResult = await invoke("scan_for_apps");
      setScanResult(result);
    } catch (err) {
      setError(err as string);
      console.error("扫描失败:", err);
    } finally {
      setIsScanning(false);
    }
  }

  const formatSize = (sizeMB: number): string => {
    if (sizeMB < 1024) {
      return `${sizeMB.toFixed(1)} MB`;
    } else {
      return `${(sizeMB / 1024).toFixed(1)} GB`;
    }
  };

  const getTypeColor = (type: string): string => {
    const colors: { [key: string]: string } = {
      "Electron": "#61dafb",
      "CEF": "#ff6b6b",
      "NWJS": "#4ecdc4",
      "CefSharp": "#45b7d1",
      "Mini Electron": "#96ceb4",
      "Mini Blink": "#ffeaa7",
    };
    return colors[type] || "#ddd";
  };

  return (
    <main className="container">
      <div className="header">
        <h1>🔍 CEF/Electron App Detector</h1>
        <p>Scan browser framework applications on your Mac</p>
        
        <button 
          onClick={scanApps} 
          disabled={isScanning}
          className="scan-button"
        >
          {isScanning ? "Scanning..." : "Start Scan"}
        </button>
      </div>

      {error && (
        <div className="error">
          <p>❌ Scan error: {error}</p>
        </div>
      )}

      {scanResult && (
        <div className="results">
          {/* Summary Statistics */}
          <div className="summary">
            <h2>📊 Summary Statistics</h2>
            <div className="summary-cards">
              <div className="summary-card">
                <h3>{scanResult.total_apps}</h3>
                <p>Apps Detected</p>
              </div>
              <div className="summary-card">
                <h3>{formatSize(scanResult.total_size_mb)}</h3>
                <p>Total App Size</p>
              </div>
              <div className="summary-card">
                <h3>{formatSize(scanResult.total_framework_size_mb)}</h3>
                <p>Total Framework Size</p>
              </div>
            </div>
          </div>

          {/* Statistics by Type */}
          <div className="type-stats">
            <h2>📈 Statistics by Type</h2>
            <div className="stats-grid">
              {scanResult.stats.map((stat) => (
                <div key={stat.app_type} className="stat-card">
                  <div 
                    className="stat-header" 
                    style={{ backgroundColor: getTypeColor(stat.app_type) }}
                  >
                    <h3>{stat.app_type}</h3>
                  </div>
                  <div className="stat-content">
                    <p><strong>{stat.count}</strong> apps</p>
                    <p><strong>{formatSize(stat.total_size_mb)}</strong> total size</p>
                  </div>
                </div>
              ))}
            </div>
          </div>

          {/* Detailed App List */}
          <div className="app-list">
            <h2>📋 Detailed App List</h2>
            <div className="table-container">
              <table>
                <thead>
                  <tr>
                    <th>App Name</th>
                    <th>Type</th>
                    <th>Size</th>
                    <th>Path</th>
                  </tr>
                </thead>
                <tbody>
                  {scanResult.apps
                    .sort((a, b) => b.size_mb - a.size_mb)
                    .map((app, index) => (
                    <tr key={index}>
                      <td className="app-name">{app.app_name}</td>
                      <td>
                        <span 
                          className="type-badge"
                          style={{ backgroundColor: getTypeColor(app.app_type) }}
                        >
                          {app.app_type}
                        </span>
                      </td>
                      <td className="size">{formatSize(app.size_mb)}</td>
                      <td className="path" title={app.path}>
                        {app.path.length > 50 
                          ? `...${app.path.slice(-50)}` 
                          : app.path}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      )}

      {!scanResult && !isScanning && !error && (
        <div className="welcome">
          <p>👆 Click "Start Scan" button to begin detecting applications</p>
        </div>
      )}
    </main>
  );
}

export default App;
