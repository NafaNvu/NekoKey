#!/usr/bin/env bash
# Build libnekokey_core.so untuk semua ABI Android dan taruh di jniLibs.
# Prasyarat: Android NDK terpasang (ANDROID_NDK_HOME), rustup + target Android, cargo-ndk.
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   cargo install cargo-ndk
set -euo pipefail
cd "$(dirname "$0")/../nekokey-core"
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o ../android/app/src/main/jniLibs build --release
