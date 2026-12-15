//! API berbasis teks untuk lapisan JNI. Dipisah dari JNI agar bisa diuji di komputer biasa.
//!
//! Format: baris dipisah `\n`, kolom dipisah `\t`.

use crate::clipboard::{ClipContent, ClipSource, Millis};
use crate::emoji::CATEGORIES;
use crate::engine::Engine;
use crate::layout::{Dir, KeyKind, Mode};
use crate::theme::Theme;
use crate::translate;

pub fn mode_from_int(i: i32) -> Mode {
    match i {
        1 => Mode::Floating,
        2 => Mode::Split,
        3 => Mode::OneHandLeft,
        4 => Mode::OneHandRight,
        _ => Mode::Full,
    }
}

pub fn key_code(k: &KeyKind) -> String {
    match k {
        KeyKind::Char(c) => format!("char:{c}"),
        KeyKind::Shift => "shift".into(),
        KeyKind::Backspace => "backspace".into(),
        KeyKind::Enter => "enter".into(),
        KeyKind::Space => "space".into(),
        KeyKind::Symbols => "symbols".into(),
        KeyKind::SymbolsPage => "symbols_page".into(),
        KeyKind::Language => "language".into(),
        KeyKind::Emoji => "emoji".into(),
        KeyKind::Clipboard => "clipboard".into(),
        KeyKind::Translate => "translate".into(),
        KeyKind::Ctrl => "ctrl".into(),
        KeyKind::Alt => "alt".into(),
        KeyKind::Tab => "tab".into(),
        KeyKind::Esc => "esc".into(),
        KeyKind::Fn(n) => format!("fn:{n}"),
        KeyKind::Arrow(d) => format!(
            "arrow:{}",
            match d {
                Dir::Up => "up",
                Dir::Down => "down",
                Dir::Left => "left",
                Dir::Right => "right",
            }
        ),
    }
}

/// Satu baris per tombol: `kode \t label \t x \t y \t lebar \t tinggi`.
pub fn layout_text(e: &Engine, w: f32, h: f32) -> String {
    let layout = e.current_layout();
    let geo = e.geometry(w, h);
    let mut out = String::new();
    for p in &geo.keys {
        let k = &layout.rows[p.row].keys[p.col];
        out.push_str(&format!(
            "{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\n",
            key_code(&k.kind),
            k.label,
            p.rect.x,
            p.rect.y,
            p.rect.w,
            p.rect.h
        ));
    }
    out
}

/// Satu baris per kategori: `ikon \t nama`. Indeks 0 selalu "Terbaru".
pub fn emoji_categories_text() -> String {
    let mut out = String::from("🕘\tTerbaru\n");
    for c in CATEGORIES {
        out.push_str(&format!("{}\t{}\n", c.icon, c.name));
    }
    out
}

/// Satu emoji per baris untuk kategori `idx` (0 = terbaru).
pub fn emoji_list_text(e: &Engine, idx: usize) -> String {
    if idx == 0 {
        e.recent_emoji().join("\n")
    } else {
        CATEGORIES.get(idx - 1).map(|c| c.emojis.join("\n")).unwrap_or_default()
    }
}

pub fn languages_text() -> String {
    Engine::languages()
        .iter()
        .map(|(c, n)| format!("{c}\t{n}\n"))
        .collect()
}

fn preview(s: &str) -> String {
    let flat: String = s.chars().map(|c| if c == '\n' || c == '\t' { ' ' } else { c }).collect();
    flat.chars().take(80).collect()
}

/// Satu baris per item: `id \t jenis(text|image|screenshot) \t pinned(0/1) \t pratinjau`.
pub fn clip_list_text(e: &Engine, now: Millis, query: &str) -> String {
    let items = if query.trim().is_empty() {
        e.clipboard.list(now)
    } else {
        e.clipboard.search(query, now)
    };
    let mut out = String::new();
    for it in items {
        let (kind, prev) = match (&it.content, it.source) {
            (ClipContent::Text(t), _) => ("text", preview(t)),
            (ClipContent::Image { mime, data }, ClipSource::Screenshot) => {
                ("screenshot", format!("{mime}, {} B", data.len()))
            }
            (ClipContent::Image { mime, data }, _) => ("image", format!("{mime}, {} B", data.len())),
        };
        out.push_str(&format!("{}\t{}\t{}\t{}\n", it.id, kind, it.pinned as u8, prev));
    }
    out
}

pub fn clip_text(e: &Engine, id: u64) -> Option<String> {
    match &e.clipboard.get(id)?.content {
        ClipContent::Text(t) => Some(t.clone()),
        _ => None,
    }
}

/// (mime, data) untuk item gambar.
pub fn clip_image(e: &Engine, id: u64) -> Option<(String, Vec<u8>)> {
    match &e.clipboard.get(id)?.content {
        ClipContent::Image { mime, data } => Some((mime.clone(), data.clone())),
        _ => None,
    }
}

/// Kosong jika berhasil, selain itu pesan kesalahan.
pub fn set_theme_text(e: &mut Engine, text: &str) -> String {
    match Theme::from_text(text) {
        Ok(t) => {
            e.theme = t;
            String::new()
        }
        Err(msg) => msg,
    }
}

pub fn load_preset(e: &mut Engine, name: &str) -> bool {
    match Theme::presets().into_iter().find(|t| t.name == name) {
        Some(t) => {
            e.theme = t;
            true
        }
        None => false,
    }
}

pub fn preset_names() -> String {
    Theme::presets().iter().map(|t| format!("{}\n", t.name)).collect()
}

/// `xy` berisi x0,y0,x1,y1,... Hasil: satu kata per baris.
pub fn swipe_text(e: &Engine, xy: &[f32], w: f32, h: f32, limit: usize) -> String {
    let pts: Vec<(f32, f32)> = xy.chunks_exact(2).map(|c| (c[0], c[1])).collect();
    e.swipe(&pts, w, h, limit).join("\n")
}

/// `OK\t<teks>` atau `ERR\t<pesan>`.
pub fn translation_result(json: &str) -> String {
    match translate::parse_response(json) {
        Ok(t) => format!("OK\t{t}"),
        Err(err) => format!("ERR\t{err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_text_has_one_line_per_key() {
        let mut e = Engine::new();
        e.set_language("en").unwrap();
        let txt = layout_text(&e, 1000.0, 400.0);
        let n_keys: usize = e.current_layout().rows.iter().map(|r| r.keys.len()).sum();
        assert_eq!(txt.lines().count(), n_keys);
        let first: Vec<&str> = txt.lines().next().unwrap().split('\t').collect();
        assert_eq!(first[0], "char:q");
        assert_eq!(first.len(), 6);
        assert!(txt.contains("space\t \t"));
    }

    #[test]
    fn mode_mapping() {
        assert_eq!(mode_from_int(0), Mode::Full);
        assert_eq!(mode_from_int(2), Mode::Split);
        assert_eq!(mode_from_int(99), Mode::Full);
    }

    #[test]
    fn clip_list_and_fetch() {
        let mut e = Engine::new();
        let a = e.on_copy_text("baris1\nbaris2", 1).unwrap();
        let s = e.on_screenshot("image/png", vec![1, 2, 3], 2).unwrap();
        let txt = clip_list_text(&e, 3, "");
        assert!(txt.contains(&format!("{s}\tscreenshot\t0\timage/png, 3 B")));
        assert!(txt.contains(&format!("{a}\ttext\t0\tbaris1 baris2")));
        assert_eq!(clip_text(&e, a).unwrap(), "baris1\nbaris2");
        assert_eq!(clip_image(&e, s).unwrap().1, vec![1, 2, 3]);
        assert!(clip_text(&e, s).is_none());
        assert_eq!(clip_list_text(&e, 3, "baris2").lines().count(), 1);
    }

    #[test]
    fn theme_and_presets() {
        let mut e = Engine::new();
        assert!(load_preset(&mut e, "sakura"));
        assert!(!load_preset(&mut e, "tidak-ada"));
        assert!(e.theme.bubble_particles);
        assert!(set_theme_text(&mut e, "accent=oops").contains("warna"));
        assert_eq!(set_theme_text(&mut e, "accent=#FF112233"), "");
        assert_eq!(e.theme.accent, 0xFF112233);
        assert_eq!(preset_names().lines().count(), 3);
    }

    #[test]
    fn swipe_text_via_flat_array() {
        use crate::swipe::Dictionary;
        let mut e = Engine::new();
        e.set_language("en").unwrap();
        e.dictionary = Dictionary::from_text("hello 100\nhero 10");
        let centers = e.char_centers(1000.0, 400.0);
        let mut xy = Vec::new();
        let seq: Vec<(f32, f32)> = "hello"
            .chars()
            .map(|c| centers.iter().find(|(k, _)| *k == c).unwrap().1.center())
            .collect();
        for win in seq.windows(2) {
            for s in 0..12 {
                let t = s as f32 / 12.0;
                xy.push(win[0].0 + (win[1].0 - win[0].0) * t);
                xy.push(win[0].1 + (win[1].1 - win[0].1) * t);
            }
        }
        xy.push(seq.last().unwrap().0);
        xy.push(seq.last().unwrap().1);
        assert!(swipe_text(&e, &xy, 1000.0, 400.0, 3).starts_with("hello"));
    }

    #[test]
    fn translation_result_format() {
        assert_eq!(translation_result("{\"translatedText\":\"hi\"}"), "OK\thi");
        assert!(translation_result("{}").starts_with("ERR\t"));
    }

    #[test]
    fn emoji_text() {
        let mut e = Engine::new();
        assert_eq!(emoji_categories_text().lines().count(), CATEGORIES.len() + 1);
        assert_eq!(emoji_list_text(&e, 0), "");
        e.emoji_used("😺");
        assert_eq!(emoji_list_text(&e, 0), "😺");
        assert!(emoji_list_text(&e, 2).contains("🐱"));
        assert_eq!(emoji_list_text(&e, 99), "");
    }

    #[test]
    fn symbol_key_codes() {
        let mut e = Engine::new();
        e.toggle_symbols();
        let txt = layout_text(&e, 1000.0, 400.0);
        assert!(txt.contains("symbols_page\t"));
        assert!(txt.contains("symbols\tABC\t"));
    }
}
