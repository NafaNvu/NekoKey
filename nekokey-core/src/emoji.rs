//! Data emoji per kategori. "Terbaru" dikelola Engine.

pub struct Category {
    pub name: &'static str,
    pub icon: &'static str,
    pub emojis: &'static [&'static str],
}

pub const CATEGORIES: &[Category] = &[
    Category {
        name: "Wajah",
        icon: "😀",
        emojis: &[
            "😀", "😃", "😄", "😁", "😆", "😅", "😂", "🤣", "😊", "😇", "🙂", "🙃", "😉", "😍", "🥰", "😘",
            "😋", "😛", "😜", "🤪", "🤔", "🤨", "😐", "😑", "😶", "🙄", "😏", "😒", "😞", "😔", "😢", "😭",
            "😤", "😠", "😡", "🥺", "😱", "😨", "😴", "🤯", "🥳", "😎", "🤓", "🤗", "🤭", "🤫", "😬", "🙏",
        ],
    },
    Category {
        name: "Hewan",
        icon: "🐱",
        emojis: &[
            "🐱", "😺", "😸", "😹", "😻", "😼", "😽", "🙀", "😿", "😾", "🐈", "🐶", "🐕", "🐭", "🐹", "🐰",
            "🦊", "🐻", "🐼", "🐨", "🐯", "🦁", "🐮", "🐷", "🐸", "🐵", "🙈", "🙉", "🙊", "🐔", "🐧", "🐦",
            "🦆", "🦉", "🐢", "🐍", "🐙", "🐠", "🐬", "🐳", "🦋", "🐝", "🐞", "🌸", "🌼", "🌳", "🍀", "🌈",
        ],
    },
    Category {
        name: "Makanan",
        icon: "🍔",
        emojis: &[
            "🍎", "🍊", "🍋", "🍌", "🍉", "🍇", "🍓", "🍒", "🍑", "🥭", "🍍", "🥥", "🥑", "🍅", "🥕", "🌽",
            "🍞", "🧀", "🍳", "🥞", "🍔", "🍟", "🍕", "🌭", "🌮", "🍜", "🍝", "🍣", "🍚", "🍛", "🍰", "🎂",
            "🍩", "🍪", "🍫", "🍬", "🍦", "☕", "🍵", "🥤", "🍺", "🍷",
        ],
    },
    Category {
        name: "Aktivitas",
        icon: "⚽",
        emojis: &[
            "⚽", "🏀", "🏈", "⚾", "🎾", "🏐", "🎱", "🏓", "🏸", "🥊", "🎯", "🎮", "🎲", "🎸", "🎹", "🎤",
            "🎧", "🎬", "🎨", "🎭", "🏆", "🥇", "🎉", "🎊", "🎈", "🎁", "🚗", "✈️", "🚀", "🏠",
        ],
    },
    Category {
        name: "Objek",
        icon: "💡",
        emojis: &[
            "📱", "💻", "⌨️", "🖥️", "📷", "🔋", "💡", "🔑", "🔒", "📌", "📎", "✏️", "📝", "📚", "📦", "💰",
            "💳", "⏰", "⌛", "🔔", "🔍", "🔧", "🔨", "🧸", "🛒", "🎒", "👓", "👕", "👟", "👑", "💎", "🧲",
        ],
    },
    Category {
        name: "Simbol",
        icon: "❤️",
        emojis: &[
            "❤️", "🧡", "💛", "💚", "💙", "💜", "🖤", "🤍", "💔", "💕", "💖", "✨", "⭐", "🌟", "🔥", "💯",
            "✅", "❌", "⚠️", "❓", "❗", "💤", "💬", "👍", "👎", "👏", "🙌", "👋", "🤝", "💪", "👀", "🎵",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_are_filled() {
        assert!(CATEGORIES.len() >= 6);
        for c in CATEGORIES {
            assert!(c.emojis.len() >= 20, "{}", c.name);
            assert!(!c.icon.is_empty());
        }
    }

    #[test]
    fn no_duplicates_within_category() {
        for c in CATEGORIES {
            let mut v: Vec<&&str> = c.emojis.iter().collect();
            v.sort();
            v.dedup();
            assert_eq!(v.len(), c.emojis.len(), "duplikat di {}", c.name);
        }
    }
}
