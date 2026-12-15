//! Mengetik dengan geser: jalur jari -> urutan huruf -> kata.

use std::collections::HashMap;

use crate::layout::Rect;

#[derive(Debug, Default, Clone)]
pub struct Dictionary {
    words: Vec<(String, u32)>,
    /// Berapa kali pengguna mengetik kata itu (bobot ekstra saat peringkat).
    user: HashMap<String, u32>,
}

impl Dictionary {
    pub fn new() -> Self {
        Self::default()
    }

    /// Format teks: satu kata per baris, opsional diikuti frekuensi ("kata 120").
    pub fn from_text(text: &str) -> Self {
        let mut d = Dictionary::new();
        for line in text.lines() {
            let mut it = line.split_whitespace();
            if let Some(w) = it.next() {
                let f = it.next().and_then(|f| f.parse().ok()).unwrap_or(1);
                d.add(w, f);
            }
        }
        d
    }

    pub fn add(&mut self, word: &str, freq: u32) {
        let w = word.to_lowercase();
        if w.is_empty() {
            return;
        }
        match self.words.iter_mut().find(|(x, _)| *x == w) {
            Some(e) => e.1 = e.1.max(freq),
            None => self.words.push((w, freq)),
        }
    }

    /// Catat satu kali pengguna mengetik kata ini.
    pub fn learn(&mut self, word: &str) {
        self.learn_n(word, 1);
    }

    pub fn learn_n(&mut self, word: &str, n: u32) {
        let w = word.to_lowercase();
        if w.is_empty() || n == 0 {
            return;
        }
        if !self.words.iter().any(|(x, _)| *x == w) {
            self.words.push((w.clone(), 1));
        }
        *self.user.entry(w).or_insert(0) += n;
    }

    /// Kata yang diawali `prefix` (selain kata itu sendiri), terbaik dulu.
    pub fn complete(&self, prefix: &str, limit: usize) -> Vec<String> {
        let p = prefix.to_lowercase();
        if p.is_empty() {
            return Vec::new();
        }
        let mut scored: Vec<(f64, &str)> = Vec::new();
        for (w, freq) in &self.words {
            if w.len() <= p.len() || !w.starts_with(&p) {
                continue;
            }
            let bonus = self.user.get(w).map_or(0.0, |n| 1.5 * ((*n as f64) + 1.0).ln());
            // Sedikit mendahulukan kata yang lebih pendek (lebih mungkin dimaksud).
            let score = ((*freq as f64) + 1.0).ln() + bonus - 0.15 * (w.len() - p.len()) as f64;
            scored.push((score, w.as_str()));
        }
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().take(limit).map(|(_, w)| w.to_string()).collect()
    }

    pub fn contains(&self, word: &str) -> bool {
        let w = word.to_lowercase();
        self.words.iter().any(|(x, _)| *x == w)
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

/// Ubah titik-titik jalur menjadi urutan huruf (tombol terdekat, tanpa pengulangan berurutan).
pub fn trace_letters(points: &[(f32, f32)], keys: &[(char, Rect)]) -> String {
    let mut out = String::new();
    for &(px, py) in points {
        let nearest = keys.iter().min_by(|a, b| {
            let da = dist2(a.1.center(), (px, py));
            let db = dist2(b.1.center(), (px, py));
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some((c, _)) = nearest {
            if out.chars().last() != Some(*c) {
                out.push(*c);
            }
        }
    }
    out
}

fn dist2(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)
}

fn collapse(s: &str) -> Vec<char> {
    let mut v: Vec<char> = Vec::new();
    for c in s.chars() {
        if v.last() != Some(&c) {
            v.push(c);
        }
    }
    v
}

fn is_subsequence(needle: &[char], hay: &[char]) -> bool {
    let mut i = 0;
    for &h in hay {
        if i < needle.len() && needle[i] == h {
            i += 1;
        }
    }
    i == needle.len()
}

/// Kata kandidat terbaik untuk sebuah jejak huruf.
pub fn suggest(dict: &Dictionary, trace: &str, limit: usize) -> Vec<String> {
    let t = collapse(trace);
    if t.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(f64, &str)> = Vec::new();
    for (w, freq) in &dict.words {
        let (Some(fc), Some(lc)) = (w.chars().next(), w.chars().next_back()) else {
            continue;
        };
        if Some(&fc) != t.first() || Some(&lc) != t.last() {
            continue;
        }
        let wc = collapse(w);
        if !is_subsequence(&wc, &t) {
            continue;
        }
        let extra = (t.len() - wc.len()) as f64;
        let bonus = dict.user.get(w).map_or(0.0, |n| 1.5 * ((*n as f64) + 1.0).ln());
        let score = ((*freq as f64) + 1.0).ln() + bonus - 0.1 * extra;
        scored.push((score, w.as_str()));
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().take(limit).map(|(_, w)| w.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: f32, y: f32) -> Rect {
        Rect { x, y, w: 10.0, h: 10.0 }
    }

    #[test]
    fn trace_collapses_repeats() {
        let keys = vec![('a', r(0.0, 0.0)), ('b', r(100.0, 0.0))];
        let pts = [(5.0, 5.0), (6.0, 5.0), (105.0, 5.0), (104.0, 5.0)];
        assert_eq!(trace_letters(&pts, &keys), "ab");
    }

    #[test]
    fn suggest_requires_endpoints_and_order() {
        let d = Dictionary::from_text("hello 100\nhelp 50\nhalo 10\nhero 5");
        let s = suggest(&d, "hgfertyuiolo", 5);
        assert_eq!(s.first().map(String::as_str), Some("hello"));
        assert!(!s.contains(&"help".to_string()));
    }

    #[test]
    fn learn_raises_rank() {
        let mut d = Dictionary::from_text("kita 1\nkata 1");
        for _ in 0..5 {
            d.learn("kata");
        }
        assert_eq!(suggest(&d, "kita", 1).first().map(String::as_str), Some("kita"));
        assert_eq!(suggest(&d, "kasta", 1).first().map(String::as_str), Some("kata"));
    }

    #[test]
    fn complete_prefix_ranking() {
        let mut d = Dictionary::from_text("kucing 500\nkuda 900\nkunci 300\nkucingku 10\nbuku 999");
        let r = d.complete("ku", 3);
        assert_eq!(r.len(), 3);
        assert!(!r.contains(&"buku".to_string()));
        assert_eq!(r[0], "kuda");
        for _ in 0..20 {
            d.learn("kunci");
        }
        assert_eq!(d.complete("ku", 1), vec!["kunci".to_string()]);
        assert!(d.complete("kuda", 5).is_empty());
        assert!(d.complete("", 5).is_empty());
        assert_eq!(d.complete("KUC", 1), vec!["kucing".to_string()]);
    }
}
