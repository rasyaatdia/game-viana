#!/usr/bin/env bash
set -e
# Pastikan Android NDK & cargo-apk sudah terpasang di Termux / Linux
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-apk || true
cargo apk build --release
echo "APK siap di: target/release/apk/"
