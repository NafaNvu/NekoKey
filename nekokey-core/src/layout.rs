//! Layout bahasa, tombol keyboard PC, dan geometri per mode.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Lengkap (lebar penuh)
    Full,
    /// Apung (lebih kecil, dapat dipindah oleh host)
    Floating,
    /// Dua ibu jari (terbelah dua dengan celah di tengah)
    Split,
    /// Satu tangan, menempel ke kiri
    OneHandLeft,
    /// Satu tangan, menempel ke kanan
    OneHandRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub enum KeyKind {
    Char(char),
    Shift,
    Backspace,
    Enter,
    Space,
    Symbols,
    SymbolsPage,
    Language,
    Emoji,
    Clipboard,
    Translate,
    Ctrl,
    Alt,
    Tab,
    Esc,
    Fn(u8),
    Arrow(Dir),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub label: String,
    pub kind: KeyKind,
    pub width: f32,
}

impl Key {
    pub fn new(label: &str, kind: KeyKind, width: f32) -> Self {
        Key { label: label.to_string(), kind, width }
    }
    pub fn ch(c: char) -> Self {
        Key::new(&c.to_string(), KeyKind::Char(c), 1.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub keys: Vec<Key>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub lang: String,
    pub name: String,
    pub rows: Vec<Row>,
}

/// (kode, nama, tiga baris huruf)
pub const LANGUAGES: &[(&str, &str, [&str; 3])] = &[
    ("en", "English", ["qwertyuiop", "asdfghjkl", "zxcvbnm"]),
    ("id", "Bahasa Indonesia", ["qwertyuiop", "asdfghjkl", "zxcvbnm"]),
    ("de", "Deutsch", ["qwertzuiop", "asdfghjkl", "yxcvbnm"]),
    ("fr", "Français", ["azertyuiop", "qsdfghjklm", "wxcvbn"]),
];

fn bottom_row(symbols_label: &str) -> Vec<Key> {
    vec![
        Key::new(symbols_label, KeyKind::Symbols, 1.5),
        Key::new("☺", KeyKind::Emoji, 1.0),
        Key::new("🌐", KeyKind::Language, 1.0),
        Key::new(" ", KeyKind::Space, 4.0),
        Key::new("📋", KeyKind::Clipboard, 1.0),
        Key::new("文", KeyKind::Translate, 1.0),
        Key::new("↵", KeyKind::Enter, 1.5),
    ]
}

impl Layout {
    /// Halaman simbol: 0 = simbol umum, 1 = simbol tambahan.
    pub fn symbols(page: u8) -> Layout {
        let (r1, r2, r3, switch) = if page == 0 {
            ("1234567890", "@#$%&-+()/", "*\"':;!?", "=\\<")
        } else {
            ("~`|•√π÷×¶∆", "£¢€¥^°={}\\", "©®™✓[]<>", "?123")
        };
        let mut third = vec![Key::new(switch, KeyKind::SymbolsPage, 1.5)];
        third.extend(r3.chars().map(Key::ch));
        third.push(Key::new("⌫", KeyKind::Backspace, 1.5));
        Layout {
            lang: "symbols".to_string(),
            name: "Simbol".to_string(),
            rows: vec![
                Row { keys: r1.chars().map(Key::ch).collect() },
                Row { keys: r2.chars().map(Key::ch).collect() },
                Row { keys: third },
                Row { keys: bottom_row("ABC") },
            ],
        }
    }

    pub fn builtin(lang: &str) -> Option<Layout> {
        let (code, name, letters) = LANGUAGES.iter().find(|(c, _, _)| *c == lang)?;
        Some(Self::from_letters(code, name, letters))
    }

    pub fn from_letters(lang: &str, name: &str, letters: &[&str; 3]) -> Layout {
        let mut rows = vec![
            Row { keys: letters[0].chars().map(Key::ch).collect() },
            Row { keys: letters[1].chars().map(Key::ch).collect() },
        ];
        let mut third = vec![Key::new("⇧", KeyKind::Shift, 1.5)];
        third.extend(letters[2].chars().map(Key::ch));
        third.push(Key::new("⌫", KeyKind::Backspace, 1.5));
        rows.push(Row { keys: third });
        rows.push(Row { keys: bottom_row("?123") });
        Layout { lang: lang.to_string(), name: name.to_string(), rows }
    }

    /// Tambah baris F1–F12 di atas dan baris Esc/Tab/Ctrl/Alt/panah di bawah.
    pub fn with_pc_keys(mut self) -> Layout {
        let fn_row = Row {
            keys: (1..=12u8)
                .map(|n| Key::new(&format!("F{n}"), KeyKind::Fn(n), 1.0))
                .collect(),
        };
        self.rows.insert(0, fn_row);
        self.rows.push(Row {
            keys: vec![
                Key::new("Esc", KeyKind::Esc, 1.0),
                Key::new("Tab", KeyKind::Tab, 1.0),
                Key::new("Ctrl", KeyKind::Ctrl, 1.25),
                Key::new("Alt", KeyKind::Alt, 1.25),
                Key::new("←", KeyKind::Arrow(Dir::Left), 1.0),
                Key::new("↑", KeyKind::Arrow(Dir::Up), 1.0),
                Key::new("↓", KeyKind::Arrow(Dir::Down), 1.0),
                Key::new("→", KeyKind::Arrow(Dir::Right), 1.0),
            ],
        });
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub row: usize,
    pub col: usize,
    pub rect: Rect,
}

#[derive(Debug, Clone)]
pub struct Geometry {
    pub frame: Rect,
    pub keys: Vec<Placed>,
}

impl Geometry {
    pub fn hit(&self, x: f32, y: f32) -> Option<&Placed> {
        self.keys.iter().find(|p| p.rect.contains(x, y))
    }
}

/// Hitung posisi setiap tombol untuk sebuah mode.
pub fn compute(layout: &Layout, mode: Mode, screen_w: f32, kb_h: f32) -> Geometry {
    let frame = match mode {
        Mode::Full | Mode::Split => Rect { x: 0.0, y: 0.0, w: screen_w, h: kb_h },
        Mode::Floating => Rect { x: screen_w * 0.1, y: 0.0, w: screen_w * 0.8, h: kb_h * 0.85 },
        Mode::OneHandLeft => Rect { x: 0.0, y: 0.0, w: screen_w * 0.75, h: kb_h },
        Mode::OneHandRight => Rect { x: screen_w * 0.25, y: 0.0, w: screen_w * 0.75, h: kb_h },
    };
    let gap = if mode == Mode::Split { frame.w * 0.18 } else { 0.0 };
    let row_h = frame.h / layout.rows.len() as f32;
    let mut keys = Vec::new();
    for (ri, row) in layout.rows.iter().enumerate() {
        let total: f32 = row.keys.iter().map(|k| k.width).sum();
        let unit = (frame.w - gap) / total;
        let mut cum = 0.0;
        for (ci, k) in row.keys.iter().enumerate() {
            let mid = cum + k.width / 2.0;
            let shift = if mode == Mode::Split && mid > total / 2.0 { gap } else { 0.0 };
            keys.push(Placed {
                row: ri,
                col: ci,
                rect: Rect {
                    x: frame.x + cum * unit + shift,
                    y: frame.y + ri as f32 * row_h,
                    w: k.width * unit,
                    h: row_h,
                },
            });
            cum += k.width;
        }
    }
    Geometry { frame, keys }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_languages_exist() {
        for (code, _, _) in LANGUAGES {
            assert!(Layout::builtin(code).is_some());
        }
        assert!(Layout::builtin("xx").is_none());
    }

    #[test]
    fn symbols_pages() {
        for page in 0..2u8 {
            let l = Layout::symbols(page);
            assert_eq!(l.rows.len(), 4);
            assert_eq!(l.rows[0].keys.len(), 10);
            assert_eq!(l.rows[1].keys.len(), 10);
            assert!(l.rows[2].keys.iter().any(|k| k.kind == KeyKind::SymbolsPage));
            assert_eq!(l.rows[3].keys[0].label, "ABC");
        }
    }

    #[test]
    fn pc_keys_add_rows() {
        let base = Layout::builtin("en").unwrap();
        let n = base.rows.len();
        let pc = base.with_pc_keys();
        assert_eq!(pc.rows.len(), n + 2);
        assert_eq!(pc.rows[0].keys.len(), 12);
        assert!(pc.rows.last().unwrap().keys.iter().any(|k| k.kind == KeyKind::Ctrl));
    }

    #[test]
    fn full_mode_fills_frame() {
        let l = Layout::builtin("id").unwrap();
        let g = compute(&l, Mode::Full, 1000.0, 400.0);
        for p in &g.keys {
            assert!(p.rect.x >= 0.0 && p.rect.x + p.rect.w <= 1000.001);
            assert!(p.rect.y + p.rect.h <= 400.001);
        }
    }

    #[test]
    fn split_has_gap() {
        let l = Layout::builtin("en").unwrap();
        let g = compute(&l, Mode::Split, 1000.0, 400.0);
        let k4 = g.keys.iter().find(|p| p.row == 0 && p.col == 4).unwrap().rect;
        let k5 = g.keys.iter().find(|p| p.row == 0 && p.col == 5).unwrap().rect;
        assert!((k5.x - (k4.x + k4.w) - 180.0).abs() < 0.01);
    }

    #[test]
    fn one_hand_and_floating_are_narrower() {
        let l = Layout::builtin("en").unwrap();
        let left = compute(&l, Mode::OneHandLeft, 1000.0, 400.0);
        let right = compute(&l, Mode::OneHandRight, 1000.0, 400.0);
        let float = compute(&l, Mode::Floating, 1000.0, 400.0);
        assert!(left.frame.w < 1000.0 && left.frame.x == 0.0);
        assert!((right.frame.x + right.frame.w - 1000.0).abs() < 0.01);
        assert!(float.frame.w < 1000.0 && float.frame.h < 400.0);
    }

    #[test]
    fn hit_test_finds_key() {
        let l = Layout::builtin("en").unwrap();
        let g = compute(&l, Mode::Full, 1000.0, 400.0);
        let p = g.hit(10.0, 10.0).unwrap();
        assert_eq!(l.rows[p.row].keys[p.col].kind, KeyKind::Char('q'));
    }
}
