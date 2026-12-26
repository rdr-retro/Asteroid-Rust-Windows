//! Compatibilidad con Windows para el código del VM escrito contra
//! `std::os::fd` / `std::os::unix` y las llamadas POSIX que usan los
//! perfiles de Android 17. En Android 2.x (el que lanza `run.ps1`)
//! estas rutas apenas se ejercitan, pero deben compilar y funcionar.

#![cfg(windows)]

use std::collections::HashMap;
use std::ffi::c_void;
use std::fs::File;
use std::net::TcpStream;
use std::os::windows::io::{AsRawHandle, AsRawSocket, FromRawHandle, FromRawSocket, IntoRawHandle, IntoRawSocket, RawSocket};
use std::sync::Mutex;

extern "C" {
    fn _get_osfhandle(fd: i32) -> isize;
    fn _open_osfhandle(osfhandle: isize, flags: i32) -> i32;
    fn GetCurrentProcess() -> isize;
    fn DuplicateHandle(
        hSourceProcessHandle: isize,
        hSourceHandle: isize,
        hTargetProcessHandle: isize,
        lpTargetHandle: *mut isize,
        dwDesiredAccess: u32,
        bInheritHandle: i32,
        dwOptions: u32,
    ) -> i32;
    fn CreatePipe(
        hReadPipe: *mut isize,
        hWritePipe: *mut isize,
        lpPipeAttributes: *mut c_void,
        nSize: u32,
    ) -> i32;
}

#[repr(C)]
struct Wsapollfd {
    fd: usize,
    events: i16,
    revents: i16,
}

#[link(name = "ws2_32")]
extern "system" {
    fn WSAPoll(fds: *mut Wsapollfd, count: u32, timeout: i32) -> i32;
    pub(crate) fn setsockopt(s: usize, level: i32, optname: i32, optval: *const c_void, optlen: i32) -> i32;
}

#[repr(C)]
struct TimeZoneInformation {
    bias: i32,
    standard_name: [u16; 32],
    standard_date: [u16; 8],
    standard_bias: i32,
    daylight_name: [u16; 32],
    daylight_date: [u16; 8],
    daylight_bias: i32,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetTimeZoneInformation(tzi: *mut TimeZoneInformation) -> u32;
}

/// Minutos que hay que sumar a UTC para la zona local de Windows.
pub fn local_offset_min() -> i32 {
    let mut tzi: TimeZoneInformation = unsafe { std::mem::zeroed() };
    if unsafe { GetTimeZoneInformation(&mut tzi) } == 0xffff_ffff {
        return 0;
    }
    -tzi.bias
}

const O_RDONLY: i32 = 0;
const O_WRONLY: i32 = 1;
const O_BINARY: i32 = 0x8000;
const DUPLICATE_SAME_ACCESS: u32 = 2;

pub type RawFd = i32;

/// Asigna un descriptor CRT estable a cada HANDLE de Windows, para que
/// `as_raw_fd()` no filtre descriptores en cada llamada.
fn crt_fd_for(handle: isize) -> i32 {
    static MAP: Mutex<Option<HashMap<isize, i32>>> = Mutex::new(None);
    if handle < 0 {
        return -1;
    }
    let mut guard = MAP.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if let Some(&fd) = map.get(&handle) {
        if unsafe { _get_osfhandle(fd) } == handle {
            return fd;
        }
        map.remove(&handle);
    }
    let fd = unsafe { _open_osfhandle(handle, 0) };
    if fd >= 0 {
        map.insert(handle, fd);
    }
    fd
}

fn handle_for_fd(fd: i32) -> isize {
    if fd < 0 { -1 } else { unsafe { _get_osfhandle(fd) } }
}

pub trait AsRawFd {
    fn as_raw_fd(&self) -> RawFd;
}

pub trait FromRawFd: Sized {
    unsafe fn from_raw_fd(fd: RawFd) -> Self;
}

pub trait IntoRawFd {
    fn into_raw_fd(self) -> RawFd;
}

impl AsRawFd for File {
    fn as_raw_fd(&self) -> RawFd {
        crt_fd_for(self.as_raw_handle() as isize)
    }
}

impl FromRawFd for File {
    unsafe fn from_raw_fd(fd: RawFd) -> Self {
        let handle = handle_for_fd(fd);
        if handle < 0 {
            return File::open("NUL").unwrap();
        }
        File::from_raw_handle(handle as *mut c_void)
    }
}

impl IntoRawFd for File {
    fn into_raw_fd(self) -> RawFd {
        let handle = self.into_raw_handle() as isize;
        unsafe { _open_osfhandle(handle, 0) }
    }
}

impl AsRawFd for TcpStream {
    fn as_raw_fd(&self) -> RawFd {
        self.as_raw_socket() as RawFd
    }
}

impl FromRawFd for TcpStream {
    unsafe fn from_raw_fd(fd: RawFd) -> Self {
        TcpStream::from_raw_socket(fd as RawSocket)
    }
}

impl IntoRawFd for TcpStream {
    fn into_raw_fd(self) -> RawFd {
        self.into_raw_socket() as RawFd
    }
}

/// `std::os::unix::fs::MetadataExt` equivalente: Windows no expone
/// inode, dispositivo ni todos los tiempos; se devuelven valores
/// estables derivados del metadata disponible.
#[allow(dead_code)]
pub trait MetadataExt {
    fn mode(&self) -> u32;
    fn ctime(&self) -> i64;
    fn ctime_nsec(&self) -> i64;
    fn mtime(&self) -> i64;
    fn mtime_nsec(&self) -> i64;
    fn atime(&self) -> i64;
    fn atime_nsec(&self) -> i64;
    fn dev(&self) -> u64;
    fn ino(&self) -> u64;
}

fn secs_nanos(t: std::io::Result<std::time::SystemTime>) -> (i64, i64) {
    match t.ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
        Some(d) => (d.as_secs() as i64, d.subsec_nanos() as i64),
        None => (0, 0),
    }
}

impl MetadataExt for std::fs::Metadata {
    fn mode(&self) -> u32 {
        (if self.permissions().readonly() { 0o444 } else { 0o666 })
            | (if self.is_dir() { 0o111 } else { 0 })
    }
    fn ctime(&self) -> i64 { secs_nanos(self.created()).0 }
    fn ctime_nsec(&self) -> i64 { secs_nanos(self.created()).1 }
    fn mtime(&self) -> i64 { secs_nanos(self.modified()).0 }
    fn mtime_nsec(&self) -> i64 { secs_nanos(self.modified()).1 }
    fn atime(&self) -> i64 { secs_nanos(self.accessed()).0 }
    fn atime_nsec(&self) -> i64 { secs_nanos(self.accessed()).1 }
    fn dev(&self) -> u64 { 0 }
    fn ino(&self) -> u64 { 0 }
}

#[allow(dead_code)]
pub trait PermissionsExt {
    fn mode(&self) -> u32;
}

impl PermissionsExt for std::fs::Permissions {
    fn mode(&self) -> u32 { if self.readonly() { 0o444 } else { 0o666 } }
}

#[allow(dead_code)]
pub trait OpenOptionsExt {
    fn mode(&mut self, mode: u32) -> &mut Self;
}

impl OpenOptionsExt for std::fs::OpenOptions {
    fn mode(&mut self, _mode: u32) -> &mut Self { self }
}

#[allow(dead_code)]
pub trait FileExt {
    fn read_exact_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<()>;
}

impl FileExt for File {
    fn read_exact_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<()> {
        use std::os::windows::fs::FileExt as WinFileExt;
        let mut done = 0;
        while done < buf.len() {
            let n = self.seek_read(&mut buf[done..], offset + done as u64)?;
            if n == 0 {
                return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "read_exact_at"));
            }
            done += n;
        }
        Ok(())
    }
}

/// Sustituto de las constantes y funciones `libc` POSIX usadas por
/// los módulos de red y de descriptores de Android 17.
pub mod libc {
    #![allow(non_camel_case_types, dead_code)]
    use super::*;

    pub type c_int = i32;
    pub type c_void = std::ffi::c_void;
    pub type socklen_t = i32;
    pub const POLLIN: i16 = 0x0001;
    pub const POLLPRI: i16 = 0x0002;
    pub const POLLOUT: i16 = 0x0004;
    pub const POLLERR: i16 = 0x0008;
    pub const POLLHUP: i16 = 0x0010;
    pub const POLLNVAL: i16 = 0x0020;
    pub const SOL_SOCKET: i32 = 0xffff;
    pub const SO_KEEPALIVE: i32 = 0x0008;
    pub const F_DUPFD_CLOEXEC: i32 = 1030;
    pub const O_CLOEXEC: i32 = 0;
    pub const AF_UNIX: i32 = 1;
    pub const SOCK_STREAM: i32 = 1;
    pub const SOCK_CLOEXEC: i32 = 0;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct pollfd {
        pub fd: i32,
        pub events: i16,
        pub revents: i16,
    }

    /// `poll()` sobre descriptores CRT, HANDLEs o SOCKETs de WinSock.
    pub unsafe fn poll(fds: *mut pollfd, nfds: usize, timeout: i32) -> i32 {
        let src = std::slice::from_raw_parts_mut(fds, nfds);
        let mut ws: Vec<Wsapollfd> = src.iter().map(|p| Wsapollfd {
            fd: if p.fd < 0 { usize::MAX } else { p.fd as usize },
            events: p.events,
            revents: 0,
        }).collect();
        let rc = WSAPoll(ws.as_mut_ptr(), ws.len() as u32, timeout);
        for (dst, w) in src.iter_mut().zip(ws.iter()) {
            dst.revents = w.revents;
        }
        rc
    }

    pub unsafe fn setsockopt(s: i32, level: i32, optname: i32, optval: *const c_void, optlen: socklen_t) -> i32 {
        super::setsockopt(s as usize, level, optname, optval, optlen)
    }

    /// Par de sockets locales sobre loopback (WinSock no tiene socketpair).
    pub unsafe fn socketpair(_domain: i32, _ty: i32, _proto: i32, fds: *mut i32) -> i32 {
        let listener = match std::net::TcpListener::bind("127.0.0.1:0") {
            Ok(l) => l,
            Err(_) => return -1,
        };
        let addr = match listener.local_addr() { Ok(a) => a, Err(_) => return -1 };
        let client = match TcpStream::connect(addr) { Ok(c) => c, Err(_) => return -1 };
        let server = match listener.accept() { Ok((s, _)) => s, Err(_) => return -1 };
        *fds = client.into_raw_fd();
        *fds.add(1) = server.into_raw_fd();
        0
    }

    /// Tubería anónima con dos descriptores CRT.
    pub unsafe fn pipe2(fds: *mut i32, _flags: i32) -> i32 {
        let (mut rd, mut wr) = (0isize, 0isize);
        if CreatePipe(&mut rd, &mut wr, std::ptr::null_mut(), 0) == 0 {
            return -1;
        }
        let rfd = _open_osfhandle(rd, O_RDONLY | O_BINARY);
        let wfd = _open_osfhandle(wr, O_WRONLY | O_BINARY);
        if rfd < 0 || wfd < 0 {
            return -1;
        }
        *fds = rfd;
        *fds.add(1) = wfd;
        0
    }

    /// Duplicación de descriptor (`F_DUPFD_CLOEXEC`).
    pub unsafe fn fcntl(fd: i32, cmd: i32, _arg: i32) -> i32 {
        if cmd != F_DUPFD_CLOEXEC { return -1; }
        let h = handle_for_fd(fd);
        if h < 0 { return -1; }
        let proc = GetCurrentProcess();
        let mut dup = 0isize;
        if DuplicateHandle(proc, h, proc, &mut dup, 0, 0, DUPLICATE_SAME_ACCESS) == 0 {
            return -1;
        }
        _open_osfhandle(dup, 0)
    }
}
