//! Fungsi JNI untuk kelas Kotlin `id.nekokey.NekoNative` (sebuah `object`).
//! Pegangan (`jlong`) menunjuk ke `Mutex<Engine>` di heap.

use std::sync::Mutex;

use jni::objects::{JByteArray, JFloatArray, JObject, JString};
use jni::sys::{jboolean, jbyteArray, jint, jlong, jstring};
use jni::JNIEnv;

use crate::bridge;
use crate::engine::Engine;

fn with<R>(h: jlong, f: impl FnOnce(&mut Engine) -> R) -> R {
    // Aman selama Kotlin hanya memakai pegangan dari nativeNew yang belum di-free.
    let m = unsafe { &*(h as *const Mutex<Engine>) };
    let mut g = m.lock().unwrap_or_else(|p| p.into_inner());
    f(&mut g)
}

fn get(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(String::from).unwrap_or_default()
}

fn put(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s).map(|j| j.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn flag(v: bool) -> jboolean {
    if v {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeNew(_env: JNIEnv, _this: JObject) -> jlong {
    Box::into_raw(Box::new(Mutex::new(Engine::new()))) as jlong
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeFree(_env: JNIEnv, _this: JObject, h: jlong) {
    if h != 0 {
        unsafe { drop(Box::from_raw(h as *mut Mutex<Engine>)) };
    }
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeLanguages(mut env: JNIEnv, _this: JObject) -> jstring {
    put(&mut env, &bridge::languages_text())
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeSetLanguage(
    mut env: JNIEnv, _this: JObject, h: jlong, code: JString,
) -> jboolean {
    let code = get(&mut env, &code);
    flag(with(h, |e| e.set_language(&code).is_ok()))
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeNextLanguage(
    mut env: JNIEnv, _this: JObject, h: jlong,
) -> jstring {
    let code = with(h, |e| {
        e.next_language();
        e.language().to_string()
    });
    put(&mut env, &code)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeLanguage(mut env: JNIEnv, _this: JObject, h: jlong) -> jstring {
    let code = with(h, |e| e.language().to_string());
    put(&mut env, &code)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeSetMode(_env: JNIEnv, _this: JObject, h: jlong, mode: jint) {
    with(h, |e| e.set_mode(bridge::mode_from_int(mode)));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeSetPc(_env: JNIEnv, _this: JObject, h: jlong, on: jboolean) {
    with(h, |e| e.set_pc_keyboard(on != 0));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeSetIncognito(_env: JNIEnv, _this: JObject, h: jlong, on: jboolean) {
    with(h, |e| e.set_incognito(on != 0));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeIsIncognito(_env: JNIEnv, _this: JObject, h: jlong) -> jboolean {
    flag(with(h, |e| e.is_incognito()))
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeLayout(
    mut env: JNIEnv, _this: JObject, h: jlong, w: f32, kb_h: f32,
) -> jstring {
    let s = with(h, |e| bridge::layout_text(e, w, kb_h));
    put(&mut env, &s)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeThemeText(mut env: JNIEnv, _this: JObject, h: jlong) -> jstring {
    let s = with(h, |e| e.theme.to_text());
    put(&mut env, &s)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeSetThemeText(
    mut env: JNIEnv, _this: JObject, h: jlong, text: JString,
) -> jstring {
    let text = get(&mut env, &text);
    let r = with(h, |e| bridge::set_theme_text(e, &text));
    put(&mut env, &r)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativePresetNames(mut env: JNIEnv, _this: JObject) -> jstring {
    put(&mut env, &bridge::preset_names())
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeLoadPreset(
    mut env: JNIEnv, _this: JObject, h: jlong, name: JString,
) -> jboolean {
    let name = get(&mut env, &name);
    flag(with(h, |e| bridge::load_preset(e, &name)))
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeSwipe(
    mut env: JNIEnv, _this: JObject, h: jlong, xy: JFloatArray, w: f32, kb_h: f32, limit: jint,
) -> jstring {
    let len = env.get_array_length(&xy).unwrap_or(0) as usize;
    let mut buf = vec![0f32; len];
    if env.get_float_array_region(&xy, 0, &mut buf).is_err() {
        return put(&mut env, "");
    }
    let s = with(h, |e| bridge::swipe_text(e, &buf, w, kb_h, limit.max(1) as usize));
    put(&mut env, &s)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeLoadDictionary(
    mut env: JNIEnv, _this: JObject, h: jlong, text: JString,
) {
    let text = get(&mut env, &text);
    with(h, |e| e.load_dictionary(&text));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeCommitWord(
    mut env: JNIEnv, _this: JObject, h: jlong, word: JString,
) {
    let word = get(&mut env, &word);
    with(h, |e| e.on_word_committed(&word));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeCopyText(
    mut env: JNIEnv, _this: JObject, h: jlong, text: JString, now: jlong,
) -> jlong {
    let text = get(&mut env, &text);
    with(h, |e| e.on_copy_text(&text, now as u64)).map_or(0, |id| id as jlong)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeCopyImage(
    mut env: JNIEnv, _this: JObject, h: jlong, mime: JString, data: JByteArray, now: jlong,
) -> jlong {
    let mime = get(&mut env, &mime);
    let bytes = env.convert_byte_array(&data).unwrap_or_default();
    with(h, |e| e.on_copy_image(&mime, bytes, now as u64)).map_or(0, |id| id as jlong)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeScreenshot(
    mut env: JNIEnv, _this: JObject, h: jlong, mime: JString, data: JByteArray, now: jlong,
) -> jlong {
    let mime = get(&mut env, &mime);
    let bytes = env.convert_byte_array(&data).unwrap_or_default();
    with(h, |e| e.on_screenshot(&mime, bytes, now as u64)).map_or(0, |id| id as jlong)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipList(
    mut env: JNIEnv, _this: JObject, h: jlong, now: jlong, query: JString,
) -> jstring {
    let q = get(&mut env, &query);
    let s = with(h, |e| bridge::clip_list_text(e, now as u64, &q));
    put(&mut env, &s)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipText(
    mut env: JNIEnv, _this: JObject, h: jlong, id: jlong,
) -> jstring {
    match with(h, |e| bridge::clip_text(e, id as u64)) {
        Some(t) => put(&mut env, &t),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipImage(
    env: JNIEnv, _this: JObject, h: jlong, id: jlong,
) -> jbyteArray {
    match with(h, |e| bridge::clip_image(e, id as u64)) {
        Some((_, data)) => env.byte_array_from_slice(&data).map(|a| a.into_raw()).unwrap_or(std::ptr::null_mut()),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipImageMime(
    mut env: JNIEnv, _this: JObject, h: jlong, id: jlong,
) -> jstring {
    match with(h, |e| bridge::clip_image(e, id as u64)) {
        Some((mime, _)) => put(&mut env, &mime),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipPin(_env: JNIEnv, _this: JObject, h: jlong, id: jlong, pinned: jboolean) {
    with(h, |e| e.clipboard.pin(id as u64, pinned != 0));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipDelete(_env: JNIEnv, _this: JObject, h: jlong, id: jlong) {
    with(h, |e| e.clipboard.delete(id as u64));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipClearUnpinned(_env: JNIEnv, _this: JObject, h: jlong) {
    with(h, |e| e.clipboard.clear_unpinned());
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeClipPurge(_env: JNIEnv, _this: JObject, h: jlong, now: jlong) {
    with(h, |e| e.clipboard.purge_expired(now as u64));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeTranslateBody(
    mut env: JNIEnv, _this: JObject, text: JString, from: JString, to: JString,
) -> jstring {
    let (text, from, to) = (get(&mut env, &text), get(&mut env, &from), get(&mut env, &to));
    let from = if from.is_empty() { None } else { Some(from.as_str()) };
    put(&mut env, &crate::translate::build_request_body(&text, from, &to))
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeParseTranslation(
    mut env: JNIEnv, _this: JObject, json: JString,
) -> jstring {
    let json = get(&mut env, &json);
    put(&mut env, &bridge::translation_result(&json))
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeToggleSymbols(_env: JNIEnv, _this: JObject, h: jlong) {
    with(h, |e| e.toggle_symbols());
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeNextSymbolsPage(_env: JNIEnv, _this: JObject, h: jlong) {
    with(h, |e| e.next_symbols_page());
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeInSymbols(_env: JNIEnv, _this: JObject, h: jlong) -> jboolean {
    flag(with(h, |e| e.in_symbols()))
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeEmojiCategories(mut env: JNIEnv, _this: JObject) -> jstring {
    put(&mut env, &bridge::emoji_categories_text())
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeEmojiList(
    mut env: JNIEnv, _this: JObject, h: jlong, idx: jint,
) -> jstring {
    let s = with(h, |e| bridge::emoji_list_text(e, idx.max(0) as usize));
    put(&mut env, &s)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeEmojiUsed(
    mut env: JNIEnv, _this: JObject, h: jlong, emoji: JString,
) {
    let emoji = get(&mut env, &emoji);
    with(h, |e| e.emoji_used(&emoji));
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeExportState(mut env: JNIEnv, _this: JObject, h: jlong) -> jstring {
    let s = with(h, |e| e.export_state());
    put(&mut env, &s)
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeImportState(
    mut env: JNIEnv, _this: JObject, h: jlong, text: JString,
) -> jint {
    let text = get(&mut env, &text);
    with(h, |e| e.import_state(&text)) as jint
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeWipe(_env: JNIEnv, _this: JObject, h: jlong) {
    with(h, |e| e.wipe_personal_data());
}

#[no_mangle]
pub extern "system" fn Java_id_nekokey_NekoNative_nativeComplete(
    mut env: JNIEnv, _this: JObject, h: jlong, prefix: JString, limit: jint,
) -> jstring {
    let prefix = get(&mut env, &prefix);
    let words = with(h, |e| e.complete(&prefix, limit.max(1) as usize));
    put(&mut env, &words.join("\n"))
}
