# Latency Monitor

A Tauri-based desktop application for monitoring network latency and time synchronization across multiple systems using NTP protocol.

## Features

- **Multi-host Monitoring**: Add and monitor multiple IP addresses simultaneously
- **Real-time Updates**: Measurements update every second
- **Latency Measurement**: Displays round-trip time (RTT) in milliseconds
- **Time Synchronization Quality**: Shows clock time difference between local and remote systems
- **Color-coded Status Indicators**:
  - 🟢 Green: Excellent (< 2ms difference)
  - 🟠 Orange: Good (2-10ms difference)
  - 🔴 Red: Poor (> 10ms difference)
- **Modern UI**: Beautiful gradient design with responsive layout

## Requirements

- Node.js (v16 or later)
- Rust (latest stable)
- NTP server access on port 123

## Installation

1. Clone the repository
2. Install dependencies:
   ```bash
   npm install
   ```

## Development

To run the application in development mode:

```bash
npm run tauri:dev
```

This will:
- Start the Vite development server
- Build and run the Tauri application
- Enable hot-reload for both frontend and backend changes

## Building

To create a production build:

```bash
npm run tauri:build
```

The compiled application will be available in `src-tauri/target/release/`.

## Usage

1. Launch the application
2. Enter an IP address in the input field (e.g., `192.168.1.100`)
3. Click "Add Host" or press Enter
4. The application will immediately begin monitoring the host
5. Measurements update automatically every second
6. Click the × button on any host card to stop monitoring it

## How It Works

### Backend (Rust)

The application uses the `sntpc` library to perform NTP queries:
- Captures UTC timestamp before sending NTP request
- Sends NTP query to the remote host
- Captures UTC timestamp after receiving response
- Calculates:
  - **Round Trip Time (RTT)**: Time difference between send and receive
  - **Clock Offset**: Estimated time difference assuming symmetric network delay

### Frontend (React + TypeScript)

- Modern React with TypeScript for type safety
- Real-time updates using `setInterval`
- Color-coded visual indicators for sync quality
- Responsive grid layout for multiple hosts

## Technical Details

### NTP Protocol
- Uses port 123 (standard NTP port)
- 2-second timeout for queries
- Assumes symmetric network delay for clock offset calculation

### Time Offset Calculation
```
estimated_local_time = local_time_before_request + (RTT / 2)
clock_offset = remote_time - estimated_local_time
```

## Project Structure

```
latency_tool/
├── src-ui/              # React frontend
│   ├── App.tsx          # Main application component
│   ├── main.tsx         # React entry point
│   └── styles.css       # Application styles
├── src-tauri/           # Tauri backend
│   ├── src/
│   │   └── main.rs      # Rust backend with NTP logic
│   ├── icons/           # Application icons
│   ├── Cargo.toml       # Rust dependencies
│   └── tauri.conf.json  # Tauri configuration
├── index.html           # HTML template
├── vite.config.ts       # Vite configuration
├── tsconfig.json        # TypeScript configuration
└── package.json         # Node dependencies

```

## Configuration

You can modify the update interval by changing the interval value in `src-ui/App.tsx`:

```typescript
const interval = setInterval(() => {
  // Update logic
}, 1000); // Change this value (in milliseconds)
```

## License

ISC

## Notes

- The application requires UDP port 123 access to NTP servers
- Firewall rules may need to be configured to allow outbound UDP on port 123
- Time offset calculations assume symmetric network paths
- For best results, monitor hosts on the local network
