# Viana Farm — Rust Native Client (`v0.1.0`)

Client native **Rust + Macroquad** (60+ FPS, nol overhead GDScript) yang sudah memakai langsung `assets/map.json`, `assets/icon.png`, dan `assets/art/` dari **`viana-farm-v21`**, dengan target **Android 64-bit (`arm64-v8a`) + 32-bit (`armeabi-v7a`)**.

## Yang Sudah Aktif di v0.1.0
- Engine render native Rust + Macroquad (`FilterMode::Nearest` tajam, *viewport culling* tile/rumah/pohon).
- Kamera & gerakan halus (*smooth lerp* — bebas *"gedet-gedet"*).
- Siklus siang/malam + **kunang-kunang** otomatis malam hari.
- Kontrol sentuh joystick layar (HP) + keyboard (`WASD` / Arrow).
- Konfigurasi `Cargo.toml` siap untuk **32-bit & 64-bit** (`INTERNET` + `RECORD_AUDIO`).

## Belum Di-porting (Tahap Berikutnya)
- Login/WebSocket multiplayer sync ke `ws://viana.xmpdns.com:6045`
- UI WA pixel, Toko/Shop, Lemari Baju, Kebun interaksi, dan *proximity mic*.

## Cara Build APK (32-bit + 64-bit)
- **Paling gampang (HP tidak panas):** Upload folder ini ke repo GitHub → tab **Actions** → otomatis keluar APK **32-bit & 64-bit** di Artifacts!
- **Lokal Termux / Linux:** `bash build_android_termux.sh` (membutuhkan Android NDK + `cargo-apk`).
