# Development

## How it works

`dinput8.dll` passes all DirectInput calls to the real Windows DLL. When the game starts, it also redirects the entry of the analog steering routine, in memory only. For a wheel (`UseMode=2`) the mod writes the front-wheel angle itself; for anything else the original code runs.

The offsets in `src/hook.rs` belong to the 64-bit GOG executable. The mod compares the bytes at those places first and does nothing if they differ.

## Build

Requires Rust with a 64-bit Windows toolchain.

```
cargo test --release
cargo build --release
```

The result is `target\release\dinput8.dll`. `tools\package.ps1` builds the release zip into `dist\`.

## Release

GitHub Actions publishes the release (`.github/workflows/release.yml`).

1. Set `version` in `Cargo.toml`, run `cargo build --release` so `Cargo.lock` follows, and commit.
2. Tag that commit with the same version and push the tag:

```
git tag v0.1.0
git push origin main v0.1.0
```
