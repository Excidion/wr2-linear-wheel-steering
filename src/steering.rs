//! The wheel steering mapping that replaces the game's aid.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering::Relaxed};

/// The game's largest front-wheel angle in radians, the same for every car.
pub const MAX_ANGLE: f32 = 0.6;

/// 0 = run the original game code, 1 = use the mod. Read by the code cave.
pub static ENABLED: AtomicU8 = AtomicU8::new(1);
/// `WheelRotation / LockRotation`, stored as f32 bits.
static SCALE: AtomicU32 = AtomicU32::new(0x3F80_0000);
/// Set once the game has actually steered through the mod.
pub static USED: AtomicBool = AtomicBool::new(false);

pub fn set(enabled: bool, wheel_rotation: f32, lock_rotation: f32) {
    SCALE.store((wheel_rotation / lock_rotation).to_bits(), Relaxed);
    ENABLED.store(enabled as u8, Relaxed);
}

/// Front-wheel angle for a steering axis value in -1..1. Depends on nothing else.
pub fn angle(input: f32, scale: f32) -> f32 {
    (input * scale).clamp(-1.0, 1.0) * MAX_ANGLE
}

/// Called from inside the game's per-car input routine for wheel devices.
///
/// # Safety
/// `car` must be the game's car object, as held in `rbx` at the hook point.
pub unsafe extern "system" fn wheel_steer(car: *mut u8, input: f32) {
    let angle = angle(input, f32::from_bits(SCALE.load(Relaxed)));
    car.add(0xDA4).cast::<f32>().write(angle); // front-wheel angle
    car.add(0xDBC).cast::<f32>().write(angle); // same, without assist
    // The original divides this by its current maximum angle; keep that step.
    *car.add(0x1130).cast::<f32>() /= MAX_ANGLE;
    USED.store(true, Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_and_clamped() {
        assert_eq!(angle(0.0, 1.0), 0.0);
        assert_eq!(angle(0.5, 1.0), 0.3);
        assert_eq!(angle(-0.25, 1.0), -0.15);
        assert_eq!(angle(1.0, 1.0), MAX_ANGLE);
        // 900 degree wheel, full lock at 540: lock is reached at 60 % travel
        assert!((angle(0.6, 900.0 / 540.0) - MAX_ANGLE).abs() < 1e-6);
        assert_eq!(angle(-1.0, 900.0 / 540.0), -MAX_ANGLE);
    }
}
