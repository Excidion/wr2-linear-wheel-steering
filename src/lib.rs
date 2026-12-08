//! Drop-in `dinput8.dll` for World Racing 2 - Champion Edition (64-bit).
//!
//! The game turns analog steering into a front-wheel angle with an "aid" that
//! caps the angle by speed, bends the input and adds countersteer. For devices
//! set up as a wheel (`UseMode=2`) this replaces that with a linear mapping.
//! Gamepads and keyboard keep the original code.

mod config;
mod hook;
mod proxy;
mod steering;
mod win;
