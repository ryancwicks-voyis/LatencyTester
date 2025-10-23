import { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface LatencyResult {
  success: boolean;
  remote_time_sec: number;
  remote_time_usec: number;
  rtt_ms: number;
  clock_diff_ms: number;
  error?: string;
}

interface MonitoredHost {
  id: string;
  address: string;
  lastResult?: LatencyResult;
  lastUpdated?: Date;
}

function App() {
  const [hosts, setHosts] = useState<MonitoredHost[]>([]);
  const [newAddress, setNewAddress] = useState('');

  const measureLatency = useCallback(async (address: string): Promise<LatencyResult> => {
    try {
      const result = await invoke<LatencyResult>('measure_latency', { ipAddress: address });
      return result;
    } catch (error) {
      return {
        success: false,
        remote_time_sec: 0,
        remote_time_usec: 0,
        rtt_ms: 0,
        clock_diff_ms: 0,
        error: String(error),
      };
    }
  }, []);

  const updateHostMeasurement = useCallback(async (host: MonitoredHost) => {
    const result = await measureLatency(host.address);
    setHosts((prevHosts) =>
      prevHosts.map((h) =>
        h.id === host.id
          ? { ...h, lastResult: result, lastUpdated: new Date() }
          : h
      )
    );
  }, [measureLatency]);

  const addHost = () => {
    if (!newAddress.trim()) return;

    const newHost: MonitoredHost = {
      id: Date.now().toString(),
      address: newAddress.trim(),
    };

    setHosts((prev) => [...prev, newHost]);
    setNewAddress('');

    // Immediately measure the new host
    updateHostMeasurement(newHost);
  };

  const removeHost = (id: string) => {
    setHosts((prev) => prev.filter((h) => h.id !== id));
  };

  // Update all hosts every second
  useEffect(() => {
    if (hosts.length === 0) return;

    const interval = setInterval(() => {
      hosts.forEach((host) => {
        updateHostMeasurement(host);
      });
    }, 1000);

    return () => clearInterval(interval);
  }, [hosts, updateHostMeasurement]);

  const getColorForDiff = (diffMs: number): string => {
    const absDiff = Math.abs(diffMs);
    if (absDiff < 2) return '#22c55e'; // green
    if (absDiff < 10) return '#f97316'; // orange
    return '#ef4444'; // red
  };

  const getStatusText = (diffMs: number): string => {
    const absDiff = Math.abs(diffMs);
    if (absDiff < 2) return 'Excellent';
    if (absDiff < 10) return 'Good';
    return 'Poor';
  };

  return (
    <div className="container">
      <header>
        <h1>Latency Monitor</h1>
        <p>Monitor network latency and time synchronization across multiple systems</p>
      </header>

      <div className="add-host-section">
        <input
          type="text"
          placeholder="Enter IP address (e.g., 192.168.1.100)"
          value={newAddress}
          onChange={(e) => setNewAddress(e.target.value)}
          onKeyPress={(e) => e.key === 'Enter' && addHost()}
          className="address-input"
        />
        <button onClick={addHost} className="add-button">
          Add Host
        </button>
      </div>

      <div className="hosts-grid">
        {hosts.length === 0 ? (
          <div className="empty-state">
            <p>No hosts being monitored. Add an IP address above to get started.</p>
          </div>
        ) : (
          hosts.map((host) => (
            <div key={host.id} className="host-card">
              <div className="host-header">
                <h3>{host.address}</h3>
                <button
                  onClick={() => removeHost(host.id)}
                  className="remove-button"
                  title="Remove host"
                >
                  ×
                </button>
              </div>

              {host.lastResult ? (
                host.lastResult.success ? (
                  <div className="host-metrics">
                    <div className="metric-row">
                      <span className="metric-label">Latency:</span>
                      <span className="metric-value">
                        {host.lastResult.rtt_ms.toFixed(2)} ms
                      </span>
                    </div>

                    <div className="metric-row">
                      <span className="metric-label">Time Difference:</span>
                      <span className="metric-value">
                        {host.lastResult.clock_diff_ms.toFixed(2)} ms
                      </span>
                    </div>

                    <div className="metric-row">
                      <span className="metric-label">Sync Quality:</span>
                      <div className="sync-status">
                        <div
                          className="status-indicator"
                          style={{
                            backgroundColor: getColorForDiff(host.lastResult.clock_diff_ms),
                          }}
                        />
                        <span className="metric-value">
                          {getStatusText(host.lastResult.clock_diff_ms)}
                        </span>
                      </div>
                    </div>

                    {host.lastUpdated && (
                      <div className="last-update">
                        Last updated: {host.lastUpdated.toLocaleTimeString()}
                      </div>
                    )}
                  </div>
                ) : (
                  <div className="error-state">
                    <p>Error: {host.lastResult.error || 'Unknown error'}</p>
                  </div>
                )
              ) : (
                <div className="loading-state">
                  <p>Measuring...</p>
                </div>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
}

export default App;
