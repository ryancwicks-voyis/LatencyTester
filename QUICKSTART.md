# Quick Start Guide

## Running the Application

### Development Mode
```bash
npm run tauri:dev
```

The application window will open automatically. This mode includes:
- Hot reload for code changes
- Development console
- Faster build times

### Production Build
```bash
npm run tauri:build
```

Find the executable in:
- Windows: `src-tauri/target/release/latency-monitor.exe`
- macOS: `src-tauri/target/release/bundle/dmg/`
- Linux: `src-tauri/target/release/bundle/`

## Using the Application

### Adding a Host

1. Enter an IP address in the text field
   - Example: `192.168.36.188`
   - Example with custom port: `192.168.1.100:123`

2. Click "Add Host" or press Enter

3. The host card will appear showing:
   - **Latency**: Round-trip time in milliseconds
   - **Time Difference**: Clock offset in milliseconds
   - **Sync Quality**: Visual indicator with color
     - 🟢 Green: < 2ms (Excellent)
     - 🟠 Orange: 2-10ms (Good)
     - 🔴 Red: > 10ms (Poor)

### Removing a Host

Click the × button in the top-right corner of any host card.

### Monitoring Multiple Hosts

Add as many hosts as you need - each will update independently every second.

## Troubleshooting

### "Invalid address" Error
- Ensure the IP address is valid
- Check that the host is reachable
- Verify firewall allows UDP port 123

### "NTP query failed" Error
- The remote host might not have an NTP server running
- Network connectivity issues
- Firewall blocking UDP port 123

### "Could not create socket" Error
- Permission issues (try running as administrator on Windows)
- Another application using the same port

### No Updates Appearing
- Check that the host has an NTP server on port 123
- Verify network connectivity with `ping <ip-address>`

## Default Test Server

The original configuration used:
```
192.168.36.188:123
```

You can test with public NTP servers:
- `time.google.com` (may need DNS resolution)
- `pool.ntp.org` (may need DNS resolution)
- Use IP addresses for faster/more reliable connections

## Technical Notes

### Update Frequency
Measurements update every 1 second per host.

### Timeout
Each NTP query has a 2-second timeout.

### Network Requirements
- Outbound UDP on port 123
- Firewall exceptions may be needed

### Accuracy
Time offset calculation assumes symmetric network delay:
- More accurate on local networks
- Less accurate on high-latency connections
- Results may vary based on network conditions
