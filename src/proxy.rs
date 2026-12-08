//! Forwards every dinput8 export to the real DLL in System32.
//! The game's first call to `DirectInput8Create` also starts the mod.

use std::ffi::c_void;
use std::sync::{Once, OnceLock};

use crate::{config, hook, win};

static REAL: OnceLock<usize> = OnceLock::new();
static START: Once = Once::new();

const E_FAIL: i32 = 0x8000_4005_u32 as i32;

fn real(name: &[u8]) -> Option<*mut c_void> {
    let module = *REAL.get_or_init(|| unsafe {
        let mut dir = [0u16; 260];
        let len = win::GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) as usize;
        let mut path: Vec<u16> = dir[..len].to_vec();
        path.extend("\\dinput8.dll\0".encode_utf16());
        win::LoadLibraryW(path.as_ptr()) as usize
    });
    if module == 0 {
        return None;
    }
    let address = unsafe { win::GetProcAddress(module as *mut c_void, name.as_ptr()) };
    (!address.is_null()).then_some(address)
}

macro_rules! forward {
    ($name:ident ( $($arg:ident : $ty:ty),* ) -> $ret:ty, $fail:expr) => {
        match real(concat!(stringify!($name), "\0").as_bytes()) {
            Some(address) => {
                let function: unsafe extern "system" fn($($ty),*) -> $ret =
                    std::mem::transmute(address);
                function($($arg),*)
            }
            None => $fail,
        }
    };
}

#[no_mangle]
pub unsafe extern "system" fn DirectInput8Create(
    instance: *mut c_void,
    version: u32,
    iid: *const c_void,
    out: *mut *mut c_void,
    outer: *mut c_void,
) -> i32 {
    START.call_once(start);
    forward!(DirectInput8Create(
        instance: *mut c_void, version: u32, iid: *const c_void,
        out: *mut *mut c_void, outer: *mut c_void) -> i32, E_FAIL)
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> i32 {
    // The hook points into this DLL, so it must stay loaded (S_FALSE).
    1
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    clsid: *const c_void,
    iid: *const c_void,
    out: *mut *mut c_void,
) -> i32 {
    forward!(DllGetClassObject(
        clsid: *const c_void, iid: *const c_void, out: *mut *mut c_void) -> i32, E_FAIL)
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> i32 {
    forward!(DllRegisterServer() -> i32, E_FAIL)
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> i32 {
    forward!(DllUnregisterServer() -> i32, E_FAIL)
}

#[no_mangle]
pub unsafe extern "system" fn GetdfDIJoystick() -> *const c_void {
    forward!(GetdfDIJoystick() -> *const c_void, std::ptr::null())
}

fn start() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(folder) = exe.parent() else { return };
    let log = config::Log::create(folder.join("wr2wheel.log"));
    let ini = folder.join("wr2wheel.ini");
    config::load(&ini, &log);

    match unsafe { hook::install() } {
        Ok(()) => log.line("steering hook installed"),
        Err(reason) => {
            log.line(&format!("NOT active, game left unchanged: {reason}"));
            return;
        }
    }
    std::thread::spawn(move || config::watch(&ini, &log));
}
