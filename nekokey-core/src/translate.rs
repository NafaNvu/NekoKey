//! Terjemahan. Jaringan dikerjakan oleh platform; modul ini menyiapkan permintaan
//! (format LibreTranslate) dan membaca balasannya.

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TranslateError {
    NoTranslator,
    Network(String),
    Parse(String),
}

impl fmt::Display for TranslateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TranslateError::NoTranslator => write!(f, "penerjemah belum diatur"),
            TranslateError::Network(e) => write!(f, "gagal jaringan: {e}"),
            TranslateError::Parse(e) => write!(f, "balasan tidak valid: {e}"),
        }
    }
}

impl std::error::Error for TranslateError {}

pub trait Translator {
    /// `from` = None berarti deteksi otomatis.
    fn translate(&self, text: &str, from: Option<&str>, to: &str) -> Result<String, TranslateError>;
}

/// Penerjemah palsu untuk pengujian / mode offline sederhana.
#[derive(Default)]
pub struct MockTranslator {
    table: HashMap<(String, String), String>,
}

impl MockTranslator {
    pub fn with(mut self, text: &str, to: &str, result: &str) -> Self {
        self.table.insert((text.to_string(), to.to_string()), result.to_string());
        self
    }
}

impl Translator for MockTranslator {
    fn translate(&self, text: &str, _from: Option<&str>, to: &str) -> Result<String, TranslateError> {
        self.table
            .get(&(text.to_string(), to.to_string()))
            .cloned()
            .ok_or_else(|| TranslateError::Network("tidak ada terjemahan".into()))
    }
}

fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

/// Isi body JSON untuk POST ke endpoint `/translate` LibreTranslate.
pub fn build_request_body(text: &str, from: Option<&str>, to: &str) -> String {
    format!(
        "{{\"q\":\"{}\",\"source\":\"{}\",\"target\":\"{}\",\"format\":\"text\"}}",
        json_escape(text),
        json_escape(from.unwrap_or("auto")),
        json_escape(to)
    )
}

/// Ambil nilai `translatedText` dari balasan JSON.
pub fn parse_response(json: &str) -> Result<String, TranslateError> {
    let key = "\"translatedText\"";
    let start = json
        .find(key)
        .ok_or_else(|| TranslateError::Parse("translatedText tidak ditemukan".into()))?;
    let rest = &json[start + key.len()..];
    let rest = rest
        .trim_start()
        .strip_prefix(':')
        .ok_or_else(|| TranslateError::Parse("tanda ':' hilang".into()))?
        .trim_start();
    let mut chars = rest
        .strip_prefix('"')
        .ok_or_else(|| TranslateError::Parse("nilai bukan string".into()))?
        .chars()
        .peekable();
    let mut out = String::new();
    loop {
        match chars.next() {
            None => return Err(TranslateError::Parse("string tidak tertutup".into())),
            Some('"') => return Ok(out),
            Some('\\') => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some('u') => {
                    let hi = read_hex4(&mut chars)?;
                    if (0xD800..0xDC00).contains(&hi) {
                        if chars.next() != Some('\\') || chars.next() != Some('u') {
                            return Err(TranslateError::Parse("surrogate rusak".into()));
                        }
                        let lo = read_hex4(&mut chars)?;
                        let cp = 0x10000 + ((hi - 0xD800) << 10) + (lo.wrapping_sub(0xDC00));
                        out.push(char::from_u32(cp).ok_or_else(|| TranslateError::Parse("kode karakter salah".into()))?);
                    } else {
                        out.push(char::from_u32(hi).ok_or_else(|| TranslateError::Parse("kode karakter salah".into()))?);
                    }
                }
                _ => return Err(TranslateError::Parse("escape tidak dikenal".into())),
            },
            Some(c) => out.push(c),
        }
    }
}

fn read_hex4<I: Iterator<Item = char>>(it: &mut I) -> Result<u32, TranslateError> {
    let mut v = 0u32;
    for _ in 0..4 {
        let d = it
            .next()
            .and_then(|c| c.to_digit(16))
            .ok_or_else(|| TranslateError::Parse("hex tidak valid".into()))?;
        v = v * 16 + d;
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_body_escapes() {
        let b = build_request_body("a \"b\"\nc", None, "id");
        assert_eq!(b, "{\"q\":\"a \\\"b\\\"\\nc\",\"source\":\"auto\",\"target\":\"id\",\"format\":\"text\"}");
    }

    #[test]
    fn parses_response_with_escapes() {
        let j = "{\"translatedText\": \"Halo \\\"dunia\\\"\\n\\u00e9 \\ud83d\\ude3a\"}";
        assert_eq!(parse_response(j).unwrap(), "Halo \"dunia\"\né 😺");
    }

    #[test]
    fn parse_errors() {
        assert!(parse_response("{}").is_err());
        assert!(parse_response("{\"translatedText\": 5}").is_err());
    }

    #[test]
    fn mock_translator() {
        let t = MockTranslator::default().with("halo", "en", "hello");
        assert_eq!(t.translate("halo", None, "en").unwrap(), "hello");
        assert!(t.translate("x", None, "en").is_err());
    }
}
