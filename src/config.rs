//! `wr2wheel.ini` (reloaded while the game runs) and `wr2wheel.log`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

use crate::steering;

const DEFAULT_INI: &str = "\
; World Racing 2 linear steering mod. Changes apply about a second after saving.
; Only affects devices the game has set up as a wheel.

[Steering]
; 1 = linear steering, no speed sensitivity, no assist
; 0 = the game's original steering (for comparison)
Enabled=1

; The rotation your wheel is set to, in degrees (lock to lock)
WheelRotation=540

; How many degrees of wheel rotation give full steering lock in the game.
; Smaller = quicker steering. Must not exceed WheelRotation to reach full lock.
LockRotation=540
";

#[derive(Debug, PartialEq)]
struct Settings {
    enabled: bool,
    wheel_rotation: f32,
    lock_rotation: f32,
}

fn parse(text: &str) -> Settings {
    let mut s = Settings { enabled: true, wheel_rotation: 540.0, lock_rotation: 540.0 };
    for line in text.trim_start_matches('\u{feff}').lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let Ok(number) = value.trim().parse::<f32>() else { continue };
        if !number.is_finite() {
            continue;
        }
        match key.trim().to_ascii_lowercase().as_str() {
            "enabled" => s.enabled = number != 0.0,
            "wheelrotation" => s.wheel_rotation = number.clamp(90.0, 2520.0),
            "lockrotation" => s.lock_rotation = number.clamp(90.0, 2520.0),
            _ => {}
        }
    }
    s
}

pub struct Log(PathBuf);

impl Log {
    pub fn create(path: PathBuf) -> Log {
        let _ = fs::write(&path, concat!("WR2 Linear Wheel Steering ", env!("CARGO_PKG_VERSION"), "\r\n"));
        Log(path)
    }

    pub fn line(&self, text: &str) {
        if let Ok(mut file) = fs::OpenOptions::new().append(true).open(&self.0) {
            let _ = write!(file, "{text}\r\n");
        }
    }
}

/// Applies the ini file, creating it with defaults if it does not exist.
pub fn load(path: &Path, log: &Log) {
    if !path.exists() {
        let _ = fs::write(path, DEFAULT_INI.replace('\n', "\r\n"));
    }
    // An editor may hold the file for a moment; keep the old values then.
    if let Ok(bytes) = fs::read(path) {
        let s = parse(&String::from_utf8_lossy(&bytes));
        steering::set(s.enabled, s.wheel_rotation, s.lock_rotation);
        log.line(&format!("settings: {s:?}"));
    }
}

pub fn watch(path: &Path, log: &Log) {
    let modified = || fs::metadata(path).and_then(|m| m.modified()).ok();
    let mut last = modified();
    let mut reported = false;
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let now = modified();
        if now != last {
            last = now;
            load(path, log);
        }
        if !reported && steering::USED.load(Relaxed) {
            reported = true;
            log.line("wheel steering is in use");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_overrides() {
        let d = parse(DEFAULT_INI);
        assert_eq!(d, Settings { enabled: true, wheel_rotation: 540.0, lock_rotation: 540.0 });
        let s = parse("Enabled=0\r\n WheelRotation = 900 \r\nLockRotation=abc\r\n");
        assert_eq!(s, Settings { enabled: false, wheel_rotation: 900.0, lock_rotation: 540.0 });
        assert_eq!(parse("LockRotation=0").lock_rotation, 90.0);
        assert_eq!(parse("LockRotation=NaN").lock_rotation, 540.0);
    }
}
