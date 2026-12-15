package id.nekokey

import android.content.Context

class Prefs(ctx: Context) {
    private val sp = ctx.getSharedPreferences("nekokey", Context.MODE_PRIVATE)

    var language: String
        get() = sp.getString("lang", "id") ?: "id"
        set(v) = sp.edit().putString("lang", v).apply()
    /** 0 lengkap, 1 apung, 2 dua ibu jari, 3 satu tangan kiri, 4 satu tangan kanan */
    var mode: Int
        get() = sp.getInt("mode", 0)
        set(v) = sp.edit().putInt("mode", v).apply()
    var pc: Boolean
        get() = sp.getBoolean("pc", false)
        set(v) = sp.edit().putBoolean("pc", v).apply()
    var incognito: Boolean
        get() = sp.getBoolean("incognito", false)
        set(v) = sp.edit().putBoolean("incognito", v).apply()
    var themeText: String
        get() = sp.getString("theme", "") ?: ""
        set(v) = sp.edit().putString("theme", v).apply()
    var translateTo: String
        get() = sp.getString("translate_to", "en") ?: "en"
        set(v) = sp.edit().putString("translate_to", v).apply()
    /** Endpoint LibreTranslate (disarankan self-host; server publik mungkin butuh API key). */
    var endpoint: String
        get() = sp.getString("endpoint", "https://libretranslate.com/translate") ?: ""
        set(v) = sp.edit().putString("endpoint", v).apply()

    /** Diatur SettingsActivity; service menghapus data pribadi saat berikutnya aktif. */
    var wipeRequested: Boolean
        get() = sp.getBoolean("wipe", false)
        set(v) = sp.edit().putBoolean("wipe", v).apply()

    fun applyTo(core: NekoCore) {
        core.setLanguage(language)
        core.setMode(mode)
        core.setPc(pc)
        if (themeText.isNotBlank()) core.setThemeText(themeText)
    }
}
