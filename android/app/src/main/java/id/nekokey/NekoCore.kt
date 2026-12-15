package id.nekokey

import android.graphics.Color
import android.graphics.RectF

class KeyInfo(val code: String, val label: String, val x: Float, val y: Float, val w: Float, val h: Float) {
    val rect = RectF(x, y, x + w, y + h)
    val isChar get() = code.startsWith("char:")
}

class ClipEntry(val id: Long, val kind: String, val pinned: Boolean, val preview: String)

class ThemeData private constructor(private val m: Map<String, String>) {
    private fun col(k: String, d: Int): Int = try { Color.parseColor(m[k] ?: "") } catch (e: Exception) { d }
    private fun num(k: String, d: Float): Float = m[k]?.toFloatOrNull() ?: d
    private fun flag(k: String, d: Boolean): Boolean = m[k]?.toBooleanStrictOrNull() ?: d

    val background = col("background", 0xFF1B1B1F.toInt())
    val key = col("key", 0xFF2C2C33.toInt())
    val keyPressed = col("key_pressed", 0xFF44444F.toInt())
    val keyText = col("key_text", 0xFFEDEDF2.toInt())
    val accent = col("accent", 0xFF8AB4F8.toInt())
    val keyRadiusDp = num("key_radius_dp", 8f)
    val fontFamily = m["font_family"] ?: "sans"
    val fontSizeSp = num("font_size_sp", 18f)
    val bold = flag("font_bold", false)
    val italic = flag("font_italic", false)
    val pressEffect = m["press_effect"] ?: "ripple"
    val popupPreview = flag("popup_preview", true)
    val bubbleParticles = flag("bubble_particles", false)
    val haptic = flag("haptic", true)

    companion object {
        fun parse(text: String): ThemeData {
            val map = HashMap<String, String>()
            for (line in text.lines()) {
                val i = line.indexOf('=')
                if (i > 0) map[line.substring(0, i).trim()] = line.substring(i + 1).trim()
            }
            return ThemeData(map)
        }
    }
}

/** Pembungkus Kotlin untuk mesin Rust. Panggil dari thread utama. */
class NekoCore {
    private val h = NekoNative.nativeNew()

    fun close() = NekoNative.nativeFree(h)

    fun languages(): List<Pair<String, String>> =
        NekoNative.nativeLanguages().lines().filter { it.isNotBlank() }.map {
            val p = it.split('\t'); p[0] to p.getOrElse(1) { p[0] }
        }

    fun setLanguage(code: String) = NekoNative.nativeSetLanguage(h, code)
    fun nextLanguage(): String = NekoNative.nativeNextLanguage(h)
    fun language(): String = NekoNative.nativeLanguage(h)
    fun setMode(mode: Int) = NekoNative.nativeSetMode(h, mode)
    fun setPc(on: Boolean) = NekoNative.nativeSetPc(h, on)
    fun setIncognito(on: Boolean) = NekoNative.nativeSetIncognito(h, on)
    fun isIncognito() = NekoNative.nativeIsIncognito(h)

    fun layout(w: Float, kbH: Float): List<KeyInfo> =
        NekoNative.nativeLayout(h, w, kbH).lines().filter { it.isNotBlank() }.map {
            val p = it.split('\t')
            KeyInfo(p[0], p[1], p[2].toFloat(), p[3].toFloat(), p[4].toFloat(), p[5].toFloat())
        }

    fun themeText(): String = NekoNative.nativeThemeText(h)
    /** Kosong jika berhasil, selain itu pesan kesalahan. */
    fun setThemeText(text: String): String = NekoNative.nativeSetThemeText(h, text)
    fun presetNames(): List<String> = NekoNative.nativePresetNames().lines().filter { it.isNotBlank() }
    fun loadPreset(name: String) = NekoNative.nativeLoadPreset(h, name)

    fun swipe(xy: FloatArray, w: Float, kbH: Float, limit: Int = 3): List<String> =
        NekoNative.nativeSwipe(h, xy, w, kbH, limit).lines().filter { it.isNotBlank() }

    fun loadDictionary(text: String) = NekoNative.nativeLoadDictionary(h, text)
    fun commitWord(word: String) = NekoNative.nativeCommitWord(h, word)

    fun copyText(text: String, now: Long) = NekoNative.nativeCopyText(h, text, now)
    fun copyImage(mime: String, data: ByteArray, now: Long) = NekoNative.nativeCopyImage(h, mime, data, now)
    fun screenshot(mime: String, data: ByteArray, now: Long) = NekoNative.nativeScreenshot(h, mime, data, now)

    fun clipList(now: Long, query: String = ""): List<ClipEntry> =
        NekoNative.nativeClipList(h, now, query).lines().filter { it.isNotBlank() }.map {
            val p = it.split('\t', limit = 4)
            ClipEntry(p[0].toLong(), p[1], p[2] == "1", p.getOrElse(3) { "" })
        }

    fun clipText(id: Long): String? = NekoNative.nativeClipText(h, id)
    fun clipImage(id: Long): ByteArray? = NekoNative.nativeClipImage(h, id)
    fun clipImageMime(id: Long): String? = NekoNative.nativeClipImageMime(h, id)
    fun clipPin(id: Long, pinned: Boolean) = NekoNative.nativeClipPin(h, id, pinned)
    fun clipDelete(id: Long) = NekoNative.nativeClipDelete(h, id)
    fun clipClearUnpinned() = NekoNative.nativeClipClearUnpinned(h)
    fun clipPurge(now: Long) = NekoNative.nativeClipPurge(h, now)

    fun toggleSymbols() = NekoNative.nativeToggleSymbols(h)
    fun nextSymbolsPage() = NekoNative.nativeNextSymbolsPage(h)
    fun inSymbols() = NekoNative.nativeInSymbols(h)

    /** Pasangan (ikon, nama); indeks 0 = "Terbaru". */
    fun emojiCategories(): List<Pair<String, String>> =
        NekoNative.nativeEmojiCategories().lines().filter { it.isNotBlank() }.map {
            val p = it.split('\t'); p[0] to p.getOrElse(1) { "" }
        }
    fun emojiList(idx: Int): List<String> = NekoNative.nativeEmojiList(h, idx).lines().filter { it.isNotBlank() }
    fun emojiUsed(e: String) = NekoNative.nativeEmojiUsed(h, e)

    fun exportState(): String = NekoNative.nativeExportState(h)
    fun importState(text: String): Int = NekoNative.nativeImportState(h, text)
    fun wipe() = NekoNative.nativeWipe(h)
    fun complete(prefix: String, limit: Int = 3): List<String> =
        NekoNative.nativeComplete(h, prefix, limit).lines().filter { it.isNotBlank() }
}
