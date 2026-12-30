//! Copy this file to src/secrets.rs and fill it in. secrets.rs stays on your PC: it is compiled
//! into the firmware and never needs to be shared or pasted anywhere.

/// Your 2.4 GHz Wi-Fi network (the ESP32-S3 has no 5 GHz radio).
pub const WIFI_SSID: &str = "";
pub const WIFI_PASSWORD: &str = "";

/// The PC running deskbot-bridge: its IPv4 address on your home network (ipconfig shows it)
/// and the port from deskbot_config.json.
pub const BRIDGE_IP: [u8; 4] = [192, 168, 1, 50];
pub const BRIDGE_PORT: u16 = 8765;

/// Must match "token" in deskbot_config.json exactly.
pub const BRIDGE_TOKEN: &str = "";
