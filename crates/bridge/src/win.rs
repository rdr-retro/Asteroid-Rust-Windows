//! Sustituto del servidor de puente en Windows: el puente original usa
//! sockets Unix `/dev/ttyGS0` y USB gadget de Linux. Aquí la API existe
//! para que `apk-run` compile, pero no abre ningún socket.

#![allow(dead_code)]

use crate::proto::Request;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{mpsc, Arc};
use std::time::Instant;

pub enum Response {
    Ok(Vec<u8>),
    Err(String),
    Lazy(Box<dyn FnOnce() -> Result<Vec<u8>, String> + Send>),
}

impl Response {
    pub fn text(s: impl Into<String>) -> Response { Response::Ok(s.into().into_bytes()) }
    pub fn png(width: usize, height: usize, argb: Vec<u32>) -> Response {
        Response::Lazy(Box::new(move || {
            if argb.len() != width * height || width == 0 {
                return Err("captura sin píxeles".into());
            }
            Ok(crate::png::encode_rgb(width, height, &argb))
        }))
    }
}

type LocalHandler = Box<dyn Fn(&Request) -> Option<Response> + Send + Sync>;
static LOCAL: std::sync::OnceLock<LocalHandler> = std::sync::OnceLock::new();

pub fn set_local_handler(handler: LocalHandler) {
    let _ = LOCAL.set(handler);
}

pub struct Incoming {
    pub request: Request,
    reply: mpsc::Sender<Response>,
    pub received: Instant,
}

impl Incoming {
    pub fn reply(self, response: Response) {
        let _ = self.reply.send(response);
    }
}

#[derive(Default)]
pub struct BridgeState {
    pub connected: AtomicBool,
    pub served: AtomicU64,
}

pub struct Bridge {
    rx: mpsc::Receiver<Incoming>,
    pub state: Arc<BridgeState>,
}

impl Bridge {
    pub fn try_recv(&self) -> Option<Incoming> {
        self.rx.try_recv().ok()
    }

    pub fn listen_unix(_path: &Path) -> io::Result<Bridge> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "el puente Unix no está disponible en Windows"))
    }
}

pub fn sys_default_socket() -> std::path::PathBuf {
    std::env::temp_dir().join("asteroid-bridge.sock")
}
