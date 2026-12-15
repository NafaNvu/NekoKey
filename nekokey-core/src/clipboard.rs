//! Papan klip: teks, gambar, pin, pencarian, dan screenshot sementara.

pub type Millis = u64;

#[derive(Debug, Clone, PartialEq)]
pub enum ClipContent {
    Text(String),
    Image { mime: String, data: Vec<u8> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipSource {
    Copy,
    Screenshot,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClipItem {
    pub id: u64,
    pub content: ClipContent,
    pub source: ClipSource,
    pub pinned: bool,
    pub created: Millis,
    /// Jika ada, item dihapus otomatis setelah waktu ini (screenshot sementara).
    pub expires: Option<Millis>,
}

impl ClipItem {
    fn is_expired(&self, now: Millis) -> bool {
        self.expires.map_or(false, |e| now >= e)
    }
}

pub struct ClipboardStore {
    items: Vec<ClipItem>,
    next_id: u64,
    max_items: usize,
}

impl ClipboardStore {
    pub fn new(max_items: usize) -> Self {
        ClipboardStore { items: Vec::new(), next_id: 1, max_items }
    }

    fn push(&mut self, content: ClipContent, source: ClipSource, now: Millis, expires: Option<Millis>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(ClipItem { id, content, source, pinned: false, created: now, expires });
        self.evict();
        id
    }

    fn evict(&mut self) {
        while self.items.len() > self.max_items {
            let idx = self
                .items
                .iter()
                .enumerate()
                .filter(|(_, i)| !i.pinned)
                .min_by_key(|(_, i)| i.created)
                .map(|(p, _)| p);
            match idx {
                Some(p) => {
                    self.items.remove(p);
                }
                None => break,
            }
        }
    }

    /// Simpan teks. Teks yang sama tidak digandakan, hanya dinaikkan ke atas.
    pub fn add_text(&mut self, text: &str, now: Millis) -> Option<u64> {
        if text.trim().is_empty() {
            return None;
        }
        if let Some(it) = self
            .items
            .iter_mut()
            .find(|i| matches!(&i.content, ClipContent::Text(t) if t == text))
        {
            it.created = now;
            return Some(it.id);
        }
        Some(self.push(ClipContent::Text(text.to_string()), ClipSource::Copy, now, None))
    }

    pub fn add_image(&mut self, mime: &str, data: Vec<u8>, now: Millis) -> Option<u64> {
        if data.is_empty() {
            return None;
        }
        Some(self.push(ClipContent::Image { mime: mime.to_string(), data }, ClipSource::Copy, now, None))
    }

    /// Screenshot baru: disimpan sementara sampai `ttl_ms` berlalu, kecuali di-pin.
    pub fn add_screenshot(&mut self, mime: &str, data: Vec<u8>, now: Millis, ttl_ms: Millis) -> Option<u64> {
        if data.is_empty() {
            return None;
        }
        Some(self.push(
            ClipContent::Image { mime: mime.to_string(), data },
            ClipSource::Screenshot,
            now,
            Some(now + ttl_ms),
        ))
    }

    /// Pin/lepas pin. Item yang di-pin tidak kedaluwarsa dan tidak ikut terhapus otomatis.
    pub fn pin(&mut self, id: u64, pinned: bool) -> bool {
        match self.items.iter_mut().find(|i| i.id == id) {
            Some(it) => {
                it.pinned = pinned;
                if pinned {
                    it.expires = None;
                }
                true
            }
            None => false,
        }
    }

    pub fn delete(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.id != id);
        self.items.len() != before
    }

    pub fn clear_all(&mut self) {
        self.items.clear();
    }

    pub fn clear_unpinned(&mut self) {
        self.items.retain(|i| i.pinned);
    }

    pub fn purge_expired(&mut self, now: Millis) {
        self.items.retain(|i| !i.is_expired(now));
    }

    /// Item yang masih berlaku: pin di atas, lalu terbaru dulu.
    pub fn list(&self, now: Millis) -> Vec<&ClipItem> {
        let mut v: Vec<&ClipItem> = self.items.iter().filter(|i| !i.is_expired(now)).collect();
        v.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then(b.created.cmp(&a.created))
                .then(b.id.cmp(&a.id))
        });
        v
    }

    pub fn search(&self, query: &str, now: Millis) -> Vec<&ClipItem> {
        let q = query.to_lowercase();
        self.list(now)
            .into_iter()
            .filter(|i| match &i.content {
                ClipContent::Text(t) => t.to_lowercase().contains(&q),
                ClipContent::Image { .. } => false,
            })
            .collect()
    }

    pub fn latest_screenshot(&self, now: Millis) -> Option<&ClipItem> {
        self.items
            .iter()
            .filter(|i| i.source == ClipSource::Screenshot && !i.is_expired(now))
            .max_by_key(|i| i.created)
    }

    /// Item teks untuk disimpan permanen: (pinned, waktu dibuat, isi).
    pub fn text_items(&self) -> Vec<(bool, Millis, &str)> {
        let mut v: Vec<(bool, Millis, &str)> = self
            .items
            .iter()
            .filter_map(|i| match &i.content {
                ClipContent::Text(t) => Some((i.pinned, i.created, t.as_str())),
                _ => None,
            })
            .collect();
        v.sort_by_key(|(_, created, _)| *created);
        v
    }

    pub fn get(&self, id: u64) -> Option<&ClipItem> {
        self.items.iter().find(|i| i.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_dedupe_and_order() {
        let mut c = ClipboardStore::new(10);
        let a = c.add_text("satu", 1).unwrap();
        c.add_text("dua", 2).unwrap();
        assert_eq!(c.add_text("satu", 3), Some(a));
        let l = c.list(3);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].id, a);
        assert!(c.add_text("   ", 4).is_none());
    }

    #[test]
    fn screenshot_expires_unless_pinned() {
        let mut c = ClipboardStore::new(10);
        let s1 = c.add_screenshot("image/png", vec![1, 2, 3], 100, 1000).unwrap();
        let s2 = c.add_screenshot("image/png", vec![4], 200, 1000).unwrap();
        assert_eq!(c.latest_screenshot(300).unwrap().id, s2);
        c.pin(s1, true);
        assert_eq!(c.list(5000).len(), 1);
        assert_eq!(c.list(5000)[0].id, s1);
        c.purge_expired(5000);
        assert!(c.get(s2).is_none());
        assert!(c.get(s1).is_some());
    }

    #[test]
    fn eviction_keeps_pinned() {
        let mut c = ClipboardStore::new(2);
        let a = c.add_text("a", 1).unwrap();
        c.pin(a, true);
        c.add_text("b", 2);
        c.add_text("c", 3);
        let ids: Vec<_> = c.list(4).iter().map(|i| i.id).collect();
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&a));
    }

    #[test]
    fn search_and_delete() {
        let mut c = ClipboardStore::new(10);
        let a = c.add_text("Halo Dunia", 1).unwrap();
        c.add_text("kucing", 2);
        assert_eq!(c.search("halo", 3).len(), 1);
        assert!(c.delete(a));
        assert!(!c.delete(a));
        assert!(c.search("halo", 3).is_empty());
    }
}
