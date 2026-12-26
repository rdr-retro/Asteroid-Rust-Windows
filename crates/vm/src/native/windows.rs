//! Sustituto mínimo del módulo `native` (solo Linux) en Windows.
//! Permite compilar el VM completo sin el cargador ELF/bionic ni el
//! traductor ARM64, que dependen de mmap/mprotect/pthread de POSIX.
//! Las apps de Android 2.x del lanzador `run.ps1` no usan estas rutas.

#![allow(dead_code)]

use crate::{Outcome, Vm, VmError};

pub(crate) fn mutf8(units: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(units.len());
    for &u in units {
        match u {
            0 => out.push(0),
            1..=0x7f => out.push(u as u8),
            0x80..=0x7ff => {
                out.push(0xc0 | (u >> 6) as u8);
                out.push(0x80 | (u & 0x3f) as u8);
            }
            _ => {
                out.push(0xe0 | (u >> 12) as u8);
                out.push(0x80 | ((u >> 6) & 0x3f) as u8);
                out.push(0x80 | (u & 0x3f) as u8);
            }
        }
    }
    out
}

pub mod gil {
    pub fn is_vm_thread() -> bool { false }
    pub fn set_displaced(_key: u32) -> u32 { 0 }
    pub fn baton_release() {}
}

pub mod bionic_abi {
    pub fn release_flocks() -> usize { 0 }
}

pub mod ndk {
    pub fn gles_string(_key: u32) -> Option<String> { None }
    pub fn thread_looper() -> usize { 0 }
    pub fn wake_thread_looper(_l: usize) {}
}

pub mod registry {
    pub fn lib_for_addr_now(_addr: usize) -> Option<(*const std::ffi::c_char, usize)> { None }
}

impl Vm {
    pub(crate) fn ndk_main_thread(&self) {}
    pub(crate) fn ndk_tick(&mut self) -> bool { false }
    pub(crate) fn surface_ready(&mut self, _holder: u32) -> bool { true }
    pub(crate) fn native_activity_lifecycle(&mut self, _act: u32, _method: &str) -> Result<(), VmError> { Ok(()) }
    pub(crate) fn native_touch(&mut self, _phase: u8, _x: i32, _y: i32) -> bool { false }
}

/// Unused import guard: `Outcome` is part of the VM interface.
const _: Option<Outcome> = None;
