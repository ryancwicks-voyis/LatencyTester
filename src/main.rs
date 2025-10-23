use sntpc::{NtpContext, StdTimestampGen, sync::get_time};

use std::net::{ToSocketAddrs, UdpSocket};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[allow(dead_code)]
const POOL_NTP_ADDR: &str = "192.168.36.188:123";

fn main() {
    let socket = UdpSocket::bind("0.0.0.0:0").expect("Unable to crate UDP socket");
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("Unable to set UDP socket read timeout");

    for addr in POOL_NTP_ADDR.to_socket_addrs().unwrap() {
        let ntp_context = NtpContext::new(StdTimestampGen::default());

        // Capture local UTC time before sending the request
        let time_before = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("SystemTime before UNIX EPOCH");
        let local_time_before_sec = time_before.as_secs();
        let local_time_before_usec = time_before.subsec_micros();

        let result = get_time(addr, &socket, ntp_context);

        // Capture local UTC time after receiving the response
        let time_after = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("SystemTime before UNIX EPOCH");
        let local_time_after_sec = time_after.as_secs();
        let local_time_after_usec = time_after.subsec_micros();

        match result {
            Ok(time) => {
                assert_ne!(time.sec(), 0);
                let seconds = time.sec();
                let microseconds = u64::from(time.sec_fraction()) * 1_000_000 / u64::from(u32::MAX);
                println!("Got time from [{POOL_NTP_ADDR}] {addr}: {seconds}.{microseconds}");

                // Calculate round trip time
                let rtt_sec = local_time_after_sec - local_time_before_sec;
                let rtt_usec = if local_time_after_usec >= local_time_before_usec {
                    local_time_after_usec - local_time_before_usec
                } else {
                    1_000_000 + local_time_after_usec - local_time_before_usec
                };
                let rtt_ms = (rtt_sec * 1000) as f64 + (rtt_usec as f64 / 1000.0);
                println!("Round trip time: {:.3} ms", rtt_ms);

                // Estimate clock time difference
                // Assume symmetric network delay, so remote time = local_time_before + (rtt/2)
                let estimated_local_time_sec = local_time_before_sec + (rtt_sec / 2);
                let estimated_local_time_usec = local_time_before_usec + (rtt_usec / 2);

                // Calculate clock difference: remote_time - estimated_local_time
                let clock_diff_sec = seconds as i64 - estimated_local_time_sec as i64;
                let clock_diff_usec = microseconds as i64 - estimated_local_time_usec as i64;
                let total_clock_diff_ms = (clock_diff_sec * 1000) as f64 + (clock_diff_usec as f64 / 1000.0);

                println!("Estimated clock difference: {:.3} ms (remote - local)", total_clock_diff_ms);
                if total_clock_diff_ms > 0.0 {
                    println!("  (Remote clock is ahead of local clock)");
                } else if total_clock_diff_ms < 0.0 {
                    println!("  (Remote clock is behind local clock)");
                } else {
                    println!("  (Clocks are synchronized)");
                }

                break;
            }
            Err(err) => println!("Err: {err:?}"),
        }

        thread::sleep(Duration::new(2, 0));
    }
}
