// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use sntpc::{sync::get_time, NtpContext, StdTimestampGen};
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize)]
struct LatencyResult {
    success: bool,
    remote_time_sec: u64,
    remote_time_usec: u64,
    rtt_ms: f64,
    clock_diff_ms: f64,
    error: Option<String>,
}

#[tauri::command]
fn measure_latency(ip_address: String) -> LatencyResult {
    // Ensure the address has a port
    let addr_string = if ip_address.contains(':') {
        ip_address
    } else {
        format!("{}:123", ip_address)
    };

    // Parse the address
    let addr: SocketAddr = match addr_string.to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(addr) => addr,
            None => {
                return LatencyResult {
                    success: false,
                    remote_time_sec: 0,
                    remote_time_usec: 0,
                    rtt_ms: 0.0,
                    clock_diff_ms: 0.0,
                    error: Some("Could not resolve address".to_string()),
                }
            }
        },
        Err(e) => {
            return LatencyResult {
                success: false,
                remote_time_sec: 0,
                remote_time_usec: 0,
                rtt_ms: 0.0,
                clock_diff_ms: 0.0,
                error: Some(format!("Invalid address: {}", e)),
            }
        }
    };

    // Create UDP socket
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            return LatencyResult {
                success: false,
                remote_time_sec: 0,
                remote_time_usec: 0,
                rtt_ms: 0.0,
                clock_diff_ms: 0.0,
                error: Some(format!("Could not create socket: {}", e)),
            }
        }
    };

    if let Err(e) = socket.set_read_timeout(Some(Duration::from_secs(2))) {
        return LatencyResult {
            success: false,
            remote_time_sec: 0,
            remote_time_usec: 0,
            rtt_ms: 0.0,
            clock_diff_ms: 0.0,
            error: Some(format!("Could not set socket timeout: {}", e)),
        };
    }

    // Capture local UTC time before sending the request
    let time_before = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH");
    let local_time_before_sec = time_before.as_secs();
    let local_time_before_usec = time_before.subsec_micros();

    // Create NTP context and get time
    let ntp_context = NtpContext::new(StdTimestampGen::default());
    let result = get_time(addr, &socket, ntp_context);

    // Capture local UTC time after receiving the response
    let time_after = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH");
    let local_time_after_sec = time_after.as_secs();
    let local_time_after_usec = time_after.subsec_micros();

    match result {
        Ok(time) => {
            let seconds = time.sec();
            let microseconds = u64::from(time.sec_fraction()) * 1_000_000 / u64::from(u32::MAX);

            // Calculate round trip time
            let rtt_sec = local_time_after_sec - local_time_before_sec;
            let rtt_usec = if local_time_after_usec >= local_time_before_usec {
                local_time_after_usec - local_time_before_usec
            } else {
                1_000_000 + local_time_after_usec - local_time_before_usec
            };
            let rtt_ms = (rtt_sec * 1000) as f64 + (rtt_usec as f64 / 1000.0);

            // Estimate clock time difference
            // Assume symmetric network delay, so remote time = local_time_before + (rtt/2)
            let estimated_local_time_sec = local_time_before_sec + (rtt_sec / 2);
            let estimated_local_time_usec = local_time_before_usec + (rtt_usec / 2);

            // Calculate clock difference: remote_time - estimated_local_time
            let clock_diff_sec = seconds as i64 - estimated_local_time_sec as i64;
            let clock_diff_usec = microseconds as i64 - estimated_local_time_usec as i64;
            let total_clock_diff_ms =
                (clock_diff_sec * 1000) as f64 + (clock_diff_usec as f64 / 1000.0);

            LatencyResult {
                success: true,
                remote_time_sec: seconds as u64,
                remote_time_usec: microseconds,
                rtt_ms,
                clock_diff_ms: total_clock_diff_ms,
                error: None,
            }
        }
        Err(e) => LatencyResult {
            success: false,
            remote_time_sec: 0,
            remote_time_usec: 0,
            rtt_ms: 0.0,
            clock_diff_ms: 0.0,
            error: Some(format!("NTP query failed: {:?}", e)),
        },
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![measure_latency])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
