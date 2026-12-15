//! NekoKey core: logika keyboard yang tidak bergantung pada platform.
//! Lapisan UI/IME (Kotlin di Android) memanggil `Engine` lewat `jni_bridge`.

pub mod bridge;
pub mod clipboard;
pub mod emoji;
pub mod engine;
pub mod layout;
pub mod swipe;
pub mod theme;
pub mod translate;

#[cfg(feature = "jni-bridge")]
pub mod jni_bridge;

pub use engine::Engine;
