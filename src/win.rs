//! The few Windows functions needed, declared by hand to avoid dependencies.

use std::ffi::c_void;

pub const MEM_COMMIT_RESERVE: u32 = 0x3000;
pub const PAGE_EXECUTE_READ: u32 = 0x20;
pub const PAGE_EXECUTE_READWRITE: u32 = 0x40;
pub const PAGE_READWRITE: u32 = 0x04;

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> *mut u8;
    pub fn LoadLibraryW(name: *const u16) -> *mut c_void;
    pub fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    pub fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
    pub fn VirtualAlloc(address: *mut u8, size: usize, kind: u32, protect: u32) -> *mut u8;
    pub fn VirtualProtect(address: *mut u8, size: usize, protect: u32, old: *mut u32) -> i32;
    pub fn FlushInstructionCache(process: *mut c_void, address: *const u8, size: usize) -> i32;
    pub fn GetCurrentProcess() -> *mut c_void;
}
