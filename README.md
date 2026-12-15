# NekoKey

Keyboard Android dengan inti Rust.

## Struktur
- `nekokey-core/`: inti Rust (layout, mode, simbol, emoji, tema, papan klip, incognito, swipe, terjemahan, simpan/muat) + jembatan JNI. `cargo test` → 42 tes.
- `android/`: proyek Android (Kotlin) yang menggambar keyboard dari data Rust.
- `.github/workflows/build.yml`: membuat APK debug otomatis di GitHub Actions.

## Cara mendapatkan APK (tanpa pasang apa pun di PC)
1. Buat repo GitHub, unggah **isi** folder ini (bukan folder `nekokey` itu sendiri).
2. Buka tab **Actions** → *Build APK* → *Run workflow* (atau cukup push ke `main`).
3. Setelah hijau, unduh artifact `nekokey-debug-apk` → `app-debug.apk`, pasang di HP (izinkan instal dari sumber tidak dikenal).

## Cara build manual
1. Pasang Android Studio, Android NDK, Rust, lalu:
   `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android && cargo install cargo-ndk`
2. `export ANDROID_NDK_HOME=...` lalu `android/build-rust.sh`.
3. Buka folder `android/` di Android Studio, jalankan di HP.
4. Di aplikasi NekoKey: (1) Aktifkan, (2) Pilih keyboard, (3) Izinkan akses screenshot.

`Cargo.lock` mengunci versi `jni-sys` dan `combine` yang kompatibel dengan Rust lama (< 1.76).

## Fitur
| Fitur | Di mana |
|---|---|
| Bahasa en/id/de/fr, tombol 🌐 | `layout.rs`, `NekoKeyService` |
| Mode lengkap, apung (seret toolbar), dua ibu jari, satu tangan kiri/kanan (tombol ⌨) | `layout.rs`, `NekoKeyboardView` |
| Keyboard PC: F1–F12, Esc, Tab, Ctrl, Alt, panah (tombol PC) | `layout.rs`, `NekoKeyService` |
| Simbol 2 halaman (?123 / ABC) | `layout.rs` |
| Emoji 6 kategori + "Terbaru" (tombol ☺) | `emoji.rs`, `EmojiPanel` |
| Tema: preset + editor teks (warna, radius, font, efek, pratinjau, gelembung) | `theme.rs`, `SettingsActivity` |
| Incognito: manual (🕶), otomatis di kolom sandi; tidak belajar/simpan apa pun | `engine.rs` |
| Papan klip: teks, gambar, pin, hapus, screenshot sementara 10 menit | `clipboard.rs`, `ClipboardPanel`, `ScreenshotWatcher` |
| Geser untuk mengetik + 3 saran, kamus 15 ribu kata per bahasa, belajar dari kebiasaan | `swipe.rs`, `NekoKeyboardView` |
| Saran melengkapi kata saat mengetik biasa (ketuk saran untuk mengganti kata + spasi) | `swipe.rs` (`complete`), `NekoKeyService` |
| Terjemahan teks (tombol 文) lewat LibreTranslate | `translate.rs`, `TranslateClient` |
| Penyimpanan permanen: kata dipelajari, emoji terbaru, papan klip (teks) | `engine.rs` (`export_state`), `NekoKeyService` |
| Tombol hapus data pribadi di pengaturan | `SettingsActivity` |

## Privasi
Kata yang dipelajari, emoji terbaru, dan teks papan klip disimpan di `files/state.bin`, **dienkripsi AES-GCM** dengan kunci di Android Keystore (jika enkripsi gagal, tidak ada yang ditulis). Gambar dan screenshot tidak disimpan permanen. Mode incognito tidak menyimpan apa pun. Terjemahan mengirim teks ke endpoint yang kamu atur. Berkas lama `state.txt` (jika ada) dibaca sekali lalu dihapus.

## Status verifikasi
- Rust: 42 tes lulus, termasuk kode JNI yang dikompilasi di komputer.
- Kotlin: dikompilasi terhadap `android.jar` (API 33) tanpa error, dengan stub untuk `androidx`. **Belum pernah dijalankan di HP/emulator.** Workflow GitHub juga belum pernah dijalankan.

## Keterbatasan
- Kamus dibuat dari daftar frekuensi kata OpenSubtitles (hermitdave/FrequencyWords, lisensi CC BY-SA 4.0 menurut repo asal; periksa sebelum merilis). Hanya kata a–z, jadi kata beraksen (mis. Prancis/Jerman) tidak ada. Belum ada prediksi kata berikutnya atau koreksi otomatis.
- Mode apung hanya menggeser keyboard ke kiri/kanan di dalam jendela keyboard; tidak bisa dipindah bebas ke atas layar.
- Simbol dan emoji berupa set dasar, belum lengkap seperti Gboard.
- Kolom cari papan klip sudah ada di Rust, belum di UI.
- Tempel gambar hanya jalan di aplikasi yang menerima gambar dari keyboard; selain itu gambar disalin ke klip sistem.
- Server LibreTranslate publik mungkin butuh API key; disarankan self-host dan isi endpoint di pengaturan.
- Belum ada Gradle wrapper (workflow memakai Gradle 8.7 dari runner).
