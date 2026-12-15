//! Tema: warna, efek tekan, gelembung, gaya font. Bisa disimpan/dimuat sebagai teks.

pub type Argb = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressEffect {
    None,
    Ripple,
    Glow,
}

impl PressEffect {
    fn as_str(self) -> &'static str {
        match self {
            PressEffect::None => "none",
            PressEffect::Ripple => "ripple",
            PressEffect::Glow => "glow",
        }
    }
    fn parse(s: &str) -> Option<Self> {
        match s {
            "none" => Some(PressEffect::None),
            "ripple" => Some(PressEffect::Ripple),
            "glow" => Some(PressEffect::Glow),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FontStyle {
    pub family: String,
    pub size_sp: f32,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub background: Argb,
    pub key: Argb,
    pub key_pressed: Argb,
    pub key_text: Argb,
    pub accent: Argb,
    pub key_radius_dp: f32,
    pub font: FontStyle,
    pub press_effect: PressEffect,
    /// Gelembung pratinjau huruf saat tombol ditekan.
    pub popup_preview: bool,
    /// Animasi gelembung melayang saat mengetik.
    pub bubble_particles: bool,
    pub haptic: bool,
}

impl Theme {
    pub fn dark() -> Theme {
        Theme {
            name: "dark".into(),
            background: 0xFF1B1B1F,
            key: 0xFF2C2C33,
            key_pressed: 0xFF44444F,
            key_text: 0xFFEDEDF2,
            accent: 0xFF8AB4F8,
            key_radius_dp: 8.0,
            font: FontStyle { family: "sans".into(), size_sp: 18.0, bold: false, italic: false },
            press_effect: PressEffect::Ripple,
            popup_preview: true,
            bubble_particles: false,
            haptic: true,
        }
    }

    pub fn light() -> Theme {
        Theme {
            name: "light".into(),
            background: 0xFFF2F2F7,
            key: 0xFFFFFFFF,
            key_pressed: 0xFFD9D9E0,
            key_text: 0xFF1B1B1F,
            accent: 0xFF1A73E8,
            ..Theme::dark()
        }
    }

    pub fn sakura() -> Theme {
        Theme {
            name: "sakura".into(),
            background: 0xFFFFE4EC,
            key: 0xFFFFF5F8,
            key_pressed: 0xFFFFB7CC,
            key_text: 0xFF5A2A3A,
            accent: 0xFFFF6F9C,
            key_radius_dp: 14.0,
            press_effect: PressEffect::Glow,
            bubble_particles: true,
            ..Theme::dark()
        }
    }

    pub fn presets() -> Vec<Theme> {
        vec![Theme::dark(), Theme::light(), Theme::sakura()]
    }

    pub fn to_text(&self) -> String {
        let c = |v: Argb| format!("#{:08X}", v);
        format!(
            "name={}\nbackground={}\nkey={}\nkey_pressed={}\nkey_text={}\naccent={}\nkey_radius_dp={}\nfont_family={}\nfont_size_sp={}\nfont_bold={}\nfont_italic={}\npress_effect={}\npopup_preview={}\nbubble_particles={}\nhaptic={}\n",
            self.name, c(self.background), c(self.key), c(self.key_pressed), c(self.key_text),
            c(self.accent), self.key_radius_dp, self.font.family, self.font.size_sp,
            self.font.bold, self.font.italic, self.press_effect.as_str(),
            self.popup_preview, self.bubble_particles, self.haptic
        )
    }

    /// Muat tema dari teks `kunci=nilai`; kunci yang tidak ada memakai tema gelap.
    pub fn from_text(text: &str) -> Result<Theme, String> {
        let mut t = Theme::dark();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line
                .split_once('=')
                .ok_or_else(|| format!("baris {}: format harus kunci=nilai", n + 1))?;
            let (k, v) = (k.trim(), v.trim());
            let color = |v: &str| -> Result<Argb, String> {
                u32::from_str_radix(v.trim_start_matches('#'), 16)
                    .map_err(|_| format!("warna tidak valid: {v}"))
            };
            let float = |v: &str| -> Result<f32, String> {
                v.parse::<f32>().map_err(|_| format!("angka tidak valid: {v}"))
            };
            let boolean = |v: &str| -> Result<bool, String> {
                v.parse::<bool>().map_err(|_| format!("boolean tidak valid: {v}"))
            };
            match k {
                "name" => t.name = v.to_string(),
                "background" => t.background = color(v)?,
                "key" => t.key = color(v)?,
                "key_pressed" => t.key_pressed = color(v)?,
                "key_text" => t.key_text = color(v)?,
                "accent" => t.accent = color(v)?,
                "key_radius_dp" => t.key_radius_dp = float(v)?,
                "font_family" => t.font.family = v.to_string(),
                "font_size_sp" => t.font.size_sp = float(v)?,
                "font_bold" => t.font.bold = boolean(v)?,
                "font_italic" => t.font.italic = boolean(v)?,
                "press_effect" => {
                    t.press_effect =
                        PressEffect::parse(v).ok_or_else(|| format!("efek tidak dikenal: {v}"))?
                }
                "popup_preview" => t.popup_preview = boolean(v)?,
                "bubble_particles" => t.bubble_particles = boolean(v)?,
                "haptic" => t.haptic = boolean(v)?,
                other => return Err(format!("kunci tidak dikenal: {other}")),
            }
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_presets() {
        for t in Theme::presets() {
            assert_eq!(Theme::from_text(&t.to_text()).unwrap(), t);
        }
    }

    #[test]
    fn partial_text_overrides_defaults() {
        let t = Theme::from_text("accent=#FF00FF00\nfont_bold=true\n").unwrap();
        assert_eq!(t.accent, 0xFF00FF00);
        assert!(t.font.bold);
        assert_eq!(t.key, Theme::dark().key);
    }

    #[test]
    fn bad_input_is_rejected() {
        assert!(Theme::from_text("warna=merah").is_err());
        assert!(Theme::from_text("accent=zzz").is_err());
        assert!(Theme::from_text("bukan format").is_err());
    }
}
