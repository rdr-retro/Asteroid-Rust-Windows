//! ASTEROID bridge: lets a test tool on Ubuntu (asteroid-ctl, and
//! through it Claude) detect, watch and drive a device running
//! asteroid-rust — the Galaxy M11 over a USB cable, or a desktop
//! apk-run window over a local socket — to chase errors and load
//! times on the real hardware: screenshots, taps, keys, typed text,
//! app launches with their timings, logs, memory and frame times.

#[cfg(unix)]
pub mod client;
#[cfg(unix)]
pub mod gadget;
pub mod png;
pub mod proto;
#[cfg(unix)]
pub mod server;
#[cfg(unix)]
pub mod sys;
#[cfg(windows)]
#[path = "win.rs"]
pub mod server;
#[cfg(windows)]
pub mod sys {
    pub fn default_socket() -> std::path::PathBuf {
        std::env::temp_dir().join("asteroid-bridge.sock")
    }
    pub fn proc_report() -> String { String::new() }
}
#[cfg(feature = "vm")]
pub mod vmq;

pub use proto::{Key, Request};
pub use server::{Bridge, Incoming, Response};
