//! Giving the bot its Wi-Fi and PC details.
//!
//! The ready-made firmware has none built in: the bot keeps them in its own flash. This side sends
//! them over USB (the bot reads one line of text on its USB port) or, once it is connected, over
//! Wi-Fi as a "net_set" message, which the bot tries and only keeps if it can reach the bridge with
//! them. A firmware built from source can still have them compiled in from secrets.rs.
//!
//! The details are also kept here, in deskbot_net.json next to the config (git ignores it), so they
//! can be sent again after flashing. On Windows the file is encrypted (seal.rs). The Wi-Fi password is only ever sent to the bot.

use std::{
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::hub;

/// What the bot needs to connect.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct NetRec {
    pub ssid: String,
    pub password: String,
    pub ip: [u8; 4],
    pub port: u16,
    pub token: String,
}

impl NetRec {
    pub fn ip_text(&self) -> String {
        let [a, b, c, d] = self.ip;
        format!("{a}.{b}.{c}.{d}")
    }

    /// The message for the bot: over USB as "DESKBUDAI SET {..}", over Wi-Fi as {"t":"net_set",..}.
    /// The password is left out when `with_password` is false, and the bot keeps its own.
    pub fn json(&self, with_password: bool) -> Value {
        let mut v = json!({"ssid": self.ssid, "ip": self.ip_text(), "port": self.port, "token": self.token});
        if with_password {
            v["pass"] = json!(self.password);
        }
        v
    }
}

fn path() -> PathBuf {
    hub().config_path().with_file_name("deskbot_net.json")
}

pub fn load() -> Option<NetRec> {
    crate::seal::load(&path()).ok()?
}

pub fn save(r: &NetRec) -> Result<()> {
    crate::seal::write(&path(), r).context("saving the Wi-Fi details")
}

/// The USB ports with an ESP32 board of this kind on them (Espressif's own USB, which it has built in).
pub fn board_ports() -> Vec<String> {
    let ports = serialport::available_ports().unwrap_or_default();
    ports.into_iter().filter(|p| matches!(&p.port_type, serialport::SerialPortType::UsbPort(u) if u.vid == 0x303A)).map(|p| p.port_name).collect()
}

/// Is it a DeskBudai on this port? Asks it, for a few seconds.
pub fn is_bot(port: &str) -> bool {
    hello_usb(port).is_some()
}
/// What the DeskBudai on this port says about itself: {"version":..,"board":..,..} (null if it can't be read). None: it isn't
/// one, or it's blank.
pub fn hello_usb(port: &str) -> Option<Value> {
    let mut p = serialport::new(port, 115_200).timeout(Duration::from_millis(200)).open().ok()?;
    let _ = p.write_data_terminal_ready(false);
    let _ = p.write_request_to_send(false);
    let mut reader = BufReader::new(p.try_clone().ok()?);
    let mut heard = None;
    let t0 = Instant::now();
    let mut asked = None::<Instant>;
    while t0.elapsed() < Duration::from_secs(6) {
        if asked.is_none_or(|t| t.elapsed() > Duration::from_millis(1500)) {
            asked = Some(Instant::now());
            if p.write_all(b"DESKBUDAI HELLO\n").is_err() {
                return heard;
            }
            let _ = p.flush();
        }
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(_) => {
                if let Some(r) = line.trim().strip_prefix("DESKBUDAI OK") {
                    // (a line can be cut short by the bot's log: then it's asked again)
                    match serde_json::from_str::<Value>(r.trim()) {
                        Ok(v) if v["version"].is_string() => return Some(v),
                        _ => heard = Some(Value::Null),
                    }
                }
            }
            Err(e) if e.kind() != std::io::ErrorKind::TimedOut && e.kind() != std::io::ErrorKind::InvalidData => return heard,
            _ => {}
        }
    }
    heard
}

/// How the bot is getting on with its Wi-Fi: {"wifi":"joining|ok|password|missing","bridge":bool}.
pub fn status_usb(port: &str) -> Result<Value> {
    let mut p = serialport::new(port, 115_200).timeout(Duration::from_millis(200)).open().map_err(|e| anyhow!("can't open {port}: {e}"))?;
    let _ = p.write_data_terminal_ready(false);
    let _ = p.write_request_to_send(false);
    let mut reader = BufReader::new(p.try_clone().context("opening the port")?);
    let t0 = Instant::now();
    let mut asked = None::<Instant>;
    while t0.elapsed() < Duration::from_secs(5) {
        if asked.is_none_or(|t| t.elapsed() > Duration::from_millis(1500)) {
            asked = Some(Instant::now());
            p.write_all(b"DESKBUDAI STATUS\n").context("writing to the bot")?;
            let _ = p.flush();
        }
        let mut line = String::new();
        if reader.read_line(&mut line).is_ok() {
            if let Some(v) = line.trim().strip_prefix("DESKBUDAI OK {").and_then(|r| serde_json::from_str::<Value>(&format!("{{{r}")).ok()) {
                if v["wifi"].is_string() {
                    return Ok(v);
                }
            }
        }
    }
    bail!("the bot didn't say how its Wi-Fi is getting on")
}

/// Send the details to the bot over USB. Waits for the bot to answer (it may restart when the
/// port opens), then sends them and waits for it to say they're saved.
pub fn send_usb(port: &str, rec: &NetRec) -> Result<String> {
    if port.is_empty() {
        bail!("pick the bot's USB port first (Build and update → Find ports)");
    }
    let mut p = serialport::new(port, 115_200)
        .timeout(Duration::from_millis(200))
        .open()
        .map_err(|e| anyhow!("can't open {port}: {e} (close any other program using it)"))?;
    // both lines low: the ESP32-S3's USB port takes some combinations as "restart" or "flash mode"
    let _ = p.write_data_terminal_ready(false);
    let _ = p.write_request_to_send(false);
    let mut reader = BufReader::new(p.try_clone().context("opening the port")?);
    let mut ask = |cmd: &str, want: &str, wait: Duration| -> Result<String> {
        let t0 = Instant::now();
        let mut last_send = Instant::now() - Duration::from_secs(10);
        while t0.elapsed() < wait {
            if last_send.elapsed() > Duration::from_millis(1500) {
                p.write_all(format!("{cmd}\n").as_bytes()).context("writing to the bot")?;
                let _ = p.flush();
                last_send = Instant::now();
            }
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => {}
                Ok(_) => {
                    // the port also carries the bot's log: only our replies count
                    if let Some(r) = line.trim().strip_prefix("DESKBUDAI ") {
                        if let Some(err) = r.strip_prefix("ERR ") {
                            bail!("the bot said: {err}");
                        }
                        if let Some(ok) = r.strip_prefix("OK") {
                            let ok = ok.trim();
                            if want.is_empty() || ok.starts_with(want) {
                                return Ok(ok.to_string());
                            }
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => return Err(anyhow!("reading from the bot: {e}")),
            }
        }
        bail!("the bot didn't answer on {port}: is it plugged in, with the DeskBudai firmware on it?")
    };
    ask("DESKBUDAI HELLO", "{", Duration::from_secs(12))?;
    let line = format!("DESKBUDAI SET {}", rec.json(true));
    ask(&line, "saved", Duration::from_secs(8))?;
    Ok(format!("sent to the bot over USB: it joins {} now", rec.ssid))
}
