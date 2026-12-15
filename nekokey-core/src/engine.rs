//! Mesin utama: menyatukan layout, mode, tema, papan klip, incognito, swipe, terjemahan.

use std::collections::HashMap;

use crate::clipboard::{ClipboardStore, Millis};
use crate::layout::{compute, Geometry, KeyKind, Layout, Mode, Rect, LANGUAGES};
use crate::swipe::{suggest, trace_letters, Dictionary};
use crate::theme::Theme;
use crate::translate::{TranslateError, Translator};

/// Screenshot disimpan sementara selama 10 menit secara bawaan.
pub const DEFAULT_SCREENSHOT_TTL_MS: Millis = 10 * 60 * 1000;

pub struct Engine {
    lang: String,
    mode: Mode,
    pc_keyboard: bool,
    incognito: bool,
    pub theme: Theme,
    pub clipboard: ClipboardStore,
    pub dictionary: Dictionary,
    pub screenshot_ttl_ms: Millis,
    translator: Option<Box<dyn Translator>>,
    symbols: Option<u8>,
    learned: HashMap<String, HashMap<String, u32>>,
    recent_emoji: Vec<String>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            lang: "id".into(),
            mode: Mode::Full,
            pc_keyboard: false,
            incognito: false,
            theme: Theme::dark(),
            clipboard: ClipboardStore::new(200),
            dictionary: Dictionary::new(),
            screenshot_ttl_ms: DEFAULT_SCREENSHOT_TTL_MS,
            translator: None,
            symbols: None,
            learned: HashMap::new(),
            recent_emoji: Vec::new(),
        }
    }

    // ---- bahasa, mode, keyboard PC ----
    pub fn languages() -> Vec<(&'static str, &'static str)> {
        LANGUAGES.iter().map(|(c, n, _)| (*c, *n)).collect()
    }

    pub fn set_language(&mut self, code: &str) -> Result<(), String> {
        if Layout::builtin(code).is_none() {
            return Err(format!("bahasa tidak didukung: {code}"));
        }
        self.lang = code.to_string();
        Ok(())
    }

    /// Pindah ke bahasa berikutnya (tombol 🌐).
    pub fn next_language(&mut self) {
        let pos = LANGUAGES.iter().position(|(c, _, _)| *c == self.lang).unwrap_or(0);
        self.lang = LANGUAGES[(pos + 1) % LANGUAGES.len()].0.to_string();
    }

    pub fn language(&self) -> &str {
        &self.lang
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Tombol ?123 / ABC.
    pub fn toggle_symbols(&mut self) {
        self.symbols = if self.symbols.is_some() { None } else { Some(0) };
    }

    /// Tombol =\\< / ?123 di halaman simbol.
    pub fn next_symbols_page(&mut self) {
        if let Some(p) = self.symbols {
            self.symbols = Some(1 - p);
        }
    }

    pub fn in_symbols(&self) -> bool {
        self.symbols.is_some()
    }

    pub fn set_pc_keyboard(&mut self, on: bool) {
        self.pc_keyboard = on;
    }

    pub fn current_layout(&self) -> Layout {
        let base = match self.symbols {
            Some(page) => Layout::symbols(page),
            None => Layout::builtin(&self.lang).expect("bahasa sudah divalidasi"),
        };
        if self.pc_keyboard {
            base.with_pc_keys()
        } else {
            base
        }
    }

    pub fn geometry(&self, screen_w: f32, kb_h: f32) -> Geometry {
        compute(&self.current_layout(), self.mode, screen_w, kb_h)
    }

    // ---- incognito ----
    pub fn set_incognito(&mut self, on: bool) {
        self.incognito = on;
    }

    pub fn is_incognito(&self) -> bool {
        self.incognito
    }

    /// Kata yang selesai diketik. Dipelajari hanya jika bukan incognito.
    pub fn on_word_committed(&mut self, word: &str) {
        if self.incognito || word.chars().count() < 2 {
            return;
        }
        let w = word.to_lowercase();
        self.dictionary.learn(&w);
        *self
            .learned
            .entry(self.lang.clone())
            .or_default()
            .entry(w)
            .or_insert(0) += 1;
    }

    /// Muat kamus bahasa aktif, lalu terapkan kata yang pernah dipelajari.
    pub fn load_dictionary(&mut self, text: &str) {
        self.dictionary = Dictionary::from_text(text);
        if let Some(m) = self.learned.get(&self.lang) {
            for (w, n) in m {
                self.dictionary.learn_n(w, *n);
            }
        }
    }

    /// Hapus semua data pribadi: kata dipelajari, emoji terbaru, papan klip.
    /// Panggil `load_dictionary` lagi agar kata dipelajari hilang dari kamus aktif.
    pub fn wipe_personal_data(&mut self) {
        self.learned.clear();
        self.recent_emoji.clear();
        self.clipboard.clear_all();
    }

    // ---- emoji ----
    pub fn emoji_used(&mut self, emoji: &str) {
        if self.incognito || emoji.is_empty() {
            return;
        }
        self.recent_emoji.retain(|e| e != emoji);
        self.recent_emoji.insert(0, emoji.to_string());
        self.recent_emoji.truncate(24);
    }

    pub fn recent_emoji(&self) -> &[String] {
        &self.recent_emoji
    }

    // ---- simpan / muat ----
    /// Teks yang aman disimpan di penyimpanan privat aplikasi.
    pub fn export_state(&self) -> String {
        let mut out = String::from("NEKOKEY-STATE 1\n");
        let mut langs: Vec<&String> = self.learned.keys().collect();
        langs.sort();
        for l in langs {
            let mut ws: Vec<(&String, &u32)> = self.learned[l].iter().collect();
            ws.sort();
            for (w, n) in ws {
                out.push_str(&format!("W\t{l}\t{w}\t{n}\n"));
            }
        }
        for e in &self.recent_emoji {
            out.push_str(&format!("E\t{e}\n"));
        }
        for (pinned, created, text) in self.clipboard.text_items() {
            out.push_str(&format!("C\t{}\t{}\t{}\n", pinned as u8, created, escape(text)));
        }
        out
    }

    /// Kembalikan hasil `export_state`. Mengembalikan jumlah baris yang terbaca.
    pub fn import_state(&mut self, text: &str) -> usize {
        let mut lines = text.lines();
        if !lines.next().map_or(false, |l| l.starts_with("NEKOKEY-STATE")) {
            return 0;
        }
        let mut n = 0;
        for line in lines {
            let parts: Vec<&str> = line.splitn(4, '\t').collect();
            match parts.as_slice() {
                ["W", lang, word, count] => {
                    if let Ok(c) = count.parse::<u32>() {
                        self.learned
                            .entry((*lang).to_string())
                            .or_default()
                            .insert((*word).to_string(), c);
                        n += 1;
                    }
                }
                ["E", e] => {
                    self.recent_emoji.push((*e).to_string());
                    n += 1;
                }
                ["C", pinned, created, body] => {
                    if let Ok(created) = created.parse::<Millis>() {
                        if let Some(id) = self.clipboard.add_text(&unescape(body), created) {
                            if *pinned == "1" {
                                self.clipboard.pin(id, true);
                            }
                            n += 1;
                        }
                    }
                }
                _ => {}
            }
        }
        self.recent_emoji.truncate(24);
        n
    }

    // ---- papan klip (tidak menyimpan apa pun saat incognito) ----
    pub fn on_copy_text(&mut self, text: &str, now: Millis) -> Option<u64> {
        if self.incognito {
            return None;
        }
        self.clipboard.add_text(text, now)
    }

    pub fn on_copy_image(&mut self, mime: &str, data: Vec<u8>, now: Millis) -> Option<u64> {
        if self.incognito {
            return None;
        }
        self.clipboard.add_image(mime, data, now)
    }

    pub fn on_screenshot(&mut self, mime: &str, data: Vec<u8>, now: Millis) -> Option<u64> {
        if self.incognito {
            return None;
        }
        let ttl = self.screenshot_ttl_ms;
        self.clipboard.add_screenshot(mime, data, now, ttl)
    }

    // ---- swipe ----
    /// Pusat tombol huruf untuk geometri saat ini.
    pub fn char_centers(&self, screen_w: f32, kb_h: f32) -> Vec<(char, Rect)> {
        let layout = self.current_layout();
        self.geometry(screen_w, kb_h)
            .keys
            .iter()
            .filter_map(|p| match layout.rows[p.row].keys[p.col].kind {
                KeyKind::Char(c) => Some((c, p.rect)),
                _ => None,
            })
            .collect()
    }

    pub fn swipe(&self, points: &[(f32, f32)], screen_w: f32, kb_h: f32, limit: usize) -> Vec<String> {
        if self.symbols.is_some() {
            return Vec::new();
        }
        let keys = self.char_centers(screen_w, kb_h);
        let trace = trace_letters(points, &keys);
        suggest(&self.dictionary, &trace, limit)
    }

    /// Saran kelanjutan kata yang sedang diketik.
    pub fn complete(&self, prefix: &str, limit: usize) -> Vec<String> {
        if self.symbols.is_some() {
            return Vec::new();
        }
        self.dictionary.complete(prefix, limit)
    }

    // ---- terjemahan ----
    pub fn set_translator(&mut self, t: Box<dyn Translator>) {
        self.translator = Some(t);
    }

    pub fn translate(&self, text: &str, from: Option<&str>, to: &str) -> Result<String, TranslateError> {
        match &self.translator {
            Some(t) => t.translate(text, from, to),
            None => Err(TranslateError::NoTranslator),
        }
    }
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c => o.push(c),
        }
    }
    o
}

fn unescape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
            Some('n') => o.push('\n'),
            Some('r') => o.push('\r'),
            Some('t') => o.push('\t'),
            Some('\\') => o.push('\\'),
            Some(x) => {
                o.push('\\');
                o.push(x);
            }
            None => o.push('\\'),
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate::MockTranslator;

    fn path_for(word: &str, centers: &[(char, Rect)]) -> Vec<(f32, f32)> {
        let pts: Vec<(f32, f32)> = word
            .chars()
            .map(|c| centers.iter().find(|(k, _)| *k == c).unwrap().1.center())
            .collect();
        let mut out = Vec::new();
        for w in pts.windows(2) {
            for s in 0..12 {
                let t = s as f32 / 12.0;
                out.push((w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t));
            }
        }
        out.push(*pts.last().unwrap());
        out
    }

    #[test]
    fn swipe_finds_word() {
        let mut e = Engine::new();
        e.set_language("en").unwrap();
        e.dictionary = Dictionary::from_text("hello 100\nhero 10\nhelp 50\nhalo 10");
        let centers = e.char_centers(1000.0, 400.0);
        let path = path_for("hello", &centers);
        let res = e.swipe(&path, 1000.0, 400.0, 3);
        assert_eq!(res.first().map(String::as_str), Some("hello"));
    }

    #[test]
    fn incognito_blocks_learning_and_clipboard() {
        let mut e = Engine::new();
        e.set_incognito(true);
        e.on_word_committed("rahasia");
        assert!(!e.dictionary.contains("rahasia"));
        assert!(e.on_copy_text("sandi", 1).is_none());
        assert!(e.on_screenshot("image/png", vec![1], 1).is_none());
        e.set_incognito(false);
        e.on_word_committed("biasa");
        assert!(e.dictionary.contains("biasa"));
        assert!(e.on_copy_text("catatan", 2).is_some());
    }

    #[test]
    fn screenshot_flow() {
        let mut e = Engine::new();
        let id = e.on_screenshot("image/png", vec![9, 9], 1_000).unwrap();
        assert_eq!(e.clipboard.latest_screenshot(2_000).unwrap().id, id);
        assert!(e.clipboard.latest_screenshot(1_000 + DEFAULT_SCREENSHOT_TTL_MS).is_none());
    }

    #[test]
    fn language_mode_and_pc() {
        let mut e = Engine::new();
        assert!(e.set_language("zz").is_err());
        let before = e.language().to_string();
        e.next_language();
        assert_ne!(e.language(), before);
        e.set_pc_keyboard(true);
        assert!(e.current_layout().rows.len() >= 6);
        e.set_mode(Mode::Split);
        assert_eq!(e.mode(), Mode::Split);
        assert_eq!(Engine::languages().len(), 4);
    }

    #[test]
    fn translate_requires_translator() {
        let mut e = Engine::new();
        assert_eq!(e.translate("a", None, "en"), Err(TranslateError::NoTranslator));
        e.set_translator(Box::new(MockTranslator::default().with("kucing", "en", "cat")));
        assert_eq!(e.translate("kucing", None, "en").unwrap(), "cat");
    }

    #[test]
    fn state_roundtrip() {
        let mut e = Engine::new();
        e.set_language("id").unwrap();
        e.on_word_committed("kucing");
        e.on_word_committed("kucing");
        e.on_word_committed("a");
        e.set_language("en").unwrap();
        e.on_word_committed("hello");
        e.emoji_used("😺");
        e.emoji_used("🔥");
        e.emoji_used("😺");
        let a = e.on_copy_text("baris1\nbaris2\ttab \\ garis", 10).unwrap();
        e.clipboard.pin(a, true);
        e.on_copy_text("biasa", 20);
        let saved = e.export_state();

        let mut f = Engine::new();
        assert!(f.import_state(&saved) >= 6);
        assert_eq!(f.recent_emoji(), &["😺".to_string(), "🔥".to_string()]);
        let items = f.clipboard.list(30);
        assert_eq!(items.len(), 2);
        assert!(items[0].pinned);
        assert_eq!(f.clipboard.text_items()[0].2, "baris1\nbaris2\ttab \\ garis");
        f.set_language("id").unwrap();
        f.load_dictionary("kucing 5\nkuda 100000");
        assert_eq!(f.swipe(&[], 1000.0, 400.0, 3).len(), 0);
        assert_eq!(f.import_state("bukan state"), 0);
        // kata dipelajari tidak mencakup huruf tunggal
        assert!(!saved.contains("W\tid\ta\t"));
    }

    #[test]
    fn incognito_saves_nothing() {
        let mut e = Engine::new();
        e.set_incognito(true);
        e.on_word_committed("rahasia");
        e.emoji_used("🙈");
        e.on_copy_text("sandi", 1);
        assert_eq!(e.export_state(), "NEKOKEY-STATE 1\n");
    }

    #[test]
    fn learned_words_survive_dictionary_reload() {
        let mut e = Engine::new();
        e.set_language("en").unwrap();
        e.on_word_committed("neko");
        e.load_dictionary("hello 100");
        assert!(e.dictionary.contains("neko"));
        assert!(e.dictionary.contains("hello"));
    }

    #[test]
    fn symbols_mode() {
        let mut e = Engine::new();
        e.set_language("en").unwrap();
        assert!(!e.in_symbols());
        e.toggle_symbols();
        assert!(e.in_symbols());
        assert_eq!(e.current_layout().rows[0].keys[0].label, "1");
        e.next_symbols_page();
        assert_eq!(e.current_layout().rows[0].keys[0].label, "~");
        let centers = e.char_centers(1000.0, 400.0);
        let pts: Vec<(f32, f32)> = centers.iter().take(8).map(|(_, r)| r.center()).collect();
        assert!(e.swipe(&pts, 1000.0, 400.0, 3).is_empty());
        e.toggle_symbols();
        assert_eq!(e.current_layout().rows[0].keys[0].label, "q");
    }

    #[test]
    fn wipe_clears_everything() {
        let mut e = Engine::new();
        e.on_word_committed("neko");
        e.emoji_used("😺");
        let id = e.on_copy_text("catatan", 1).unwrap();
        e.clipboard.pin(id, true);
        e.wipe_personal_data();
        assert_eq!(e.export_state(), "NEKOKEY-STATE 1\n");
        e.load_dictionary("hello 5");
        assert!(!e.dictionary.contains("neko"));
    }
}
