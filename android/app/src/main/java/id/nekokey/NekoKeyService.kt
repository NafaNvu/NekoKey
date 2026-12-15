package id.nekokey

import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.os.SystemClock
import android.text.InputType
import android.view.KeyEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.widget.Toast
import androidx.core.content.FileProvider
import androidx.core.view.inputmethod.EditorInfoCompat
import androidx.core.view.inputmethod.InputConnectionCompat
import androidx.core.view.inputmethod.InputContentInfoCompat
import java.io.File

/** Lapisan Android: semua logika keyboard ada di Rust, kelas ini hanya menghubungkan. */
class NekoKeyService : InputMethodService(), NekoKeyboardView.Listener {

    private lateinit var core: NekoCore
    private lateinit var prefs: Prefs
    private var view: NekoKeyboardView? = null
    private var panel: ClipboardPanel? = null
    private var panelShown = false

    private val currentWord = StringBuilder()
    private var lastSwipeWord: String? = null
    private var userIncognito = false
    private var autoIncognito = false
    private var ignoreNextClip = false

    private lateinit var clipboard: ClipboardManager
    private val clipListener = ClipboardManager.OnPrimaryClipChangedListener { onSystemClip() }
    private var shots: ScreenshotWatcher? = null

    override fun onCreate() {
        super.onCreate()
        core = NekoCore()
        prefs = Prefs(this)
        prefs.applyTo(core)
        userIncognito = prefs.incognito
        loadState()
        loadDictionary()
        clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.addPrimaryClipChangedListener(clipListener)
        shots = ScreenshotWatcher(this) { mime, bytes ->
            core.screenshot(mime, bytes, System.currentTimeMillis())
            panel?.refresh()
        }.also { it.start() }
    }

    override fun onDestroy() {
        saveState()
        clipboard.removePrimaryClipChangedListener(clipListener)
        shots?.stop()
        core.close()
        super.onDestroy()
    }

    override fun onCreateInputView(): View {
        val v = NekoKeyboardView(this, core, this)
        v.theme = ThemeData.parse(core.themeText())
        v.pcOn = prefs.pc
        v.mode = prefs.mode
        v.keysHeight = keysHeightPx()
        view = v
        return v
    }

    override fun onFinishInput() {
        super.onFinishInput()
        saveState()
    }

    private val stateFile get() = File(filesDir, "state.bin")
    private val legacyStateFile get() = File(filesDir, "state.txt")

    private fun loadState() {
        try {
            if (stateFile.exists()) {
                core.importState(String(StateCrypto.decrypt(stateFile.readBytes()), Charsets.UTF_8))
            } else if (legacyStateFile.exists()) {
                core.importState(legacyStateFile.readText())
            }
        } catch (e: Exception) {
            // File rusak atau kunci hilang: mulai dari kosong.
        }
        legacyStateFile.delete()
    }

    /** Hanya menulis dalam bentuk terenkripsi; jika enkripsi gagal, tidak ada yang ditulis. */
    private fun saveState() {
        try {
            stateFile.writeBytes(StateCrypto.encrypt(core.exportState().toByteArray(Charsets.UTF_8)))
        } catch (e: Exception) {
            // Gagal menyimpan tidak boleh menghentikan keyboard.
        }
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        if (prefs.wipeRequested) {
            core.wipe()
            stateFile.delete()
            legacyStateFile.delete()
            prefs.wipeRequested = false
        }
        if (core.inSymbols()) core.toggleSymbols()
        prefs.applyTo(core)
        loadDictionary()
        // Incognito otomatis untuk kolom sandi atau aplikasi yang meminta tanpa personalisasi.
        val type = info?.inputType ?: 0
        val cls = type and InputType.TYPE_MASK_CLASS
        val variation = type and InputType.TYPE_MASK_VARIATION
        val isPassword = (cls == InputType.TYPE_CLASS_TEXT && (
            variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
                variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD ||
                variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD)) ||
            (cls == InputType.TYPE_CLASS_NUMBER && variation == InputType.TYPE_NUMBER_VARIATION_PASSWORD)
        val noLearn = ((info?.imeOptions ?: 0) and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) != 0
        autoIncognito = isPassword || noLearn
        userIncognito = prefs.incognito
        core.setIncognito(userIncognito || autoIncognito)

        currentWord.clear()
        lastSwipeWord = null
        view?.let {
            it.theme = ThemeData.parse(core.themeText())
            it.mode = prefs.mode
            it.pcOn = prefs.pc
            it.keysHeight = keysHeightPx()
            it.suggestions = emptyList()
            it.reload()
        }
        if (panelShown) hideClipboard()
    }

    private fun keysHeightPx(): Float =
        resources.displayMetrics.density * (if (prefs.pc) 300f else 230f)

    private fun loadDictionary() {
        try {
            val text = assets.open("dict_${core.language()}.txt").bufferedReader().use { it.readText() }
            core.loadDictionary(text)
        } catch (e: Exception) {
            core.loadDictionary("")
        }
    }

    // ---- tombol ----

    override fun onKey(code: String) {
        val v = view ?: return
        when {
            code.startsWith("char:") -> typeChar(code.substring(5).first())
            code == "space" -> { endWord(); commit(" "); lastSwipeWord = null; v.suggestions = emptyList(); v.invalidate() }
            code == "enter" -> { endWord(); sendKey(KeyEvent.KEYCODE_ENTER); lastSwipeWord = null; v.suggestions = emptyList(); v.invalidate() }
            code == "backspace" -> backspace()
            code == "shift" -> { v.shift = !v.shift; v.invalidate() }
            code == "ctrl" -> { v.ctrl = !v.ctrl; v.invalidate() }
            code == "alt" -> { v.alt = !v.alt; v.invalidate() }
            code == "tab" -> sendKey(KeyEvent.KEYCODE_TAB)
            code == "esc" -> sendKey(KeyEvent.KEYCODE_ESCAPE)
            code.startsWith("fn:") -> sendKey(KeyEvent.KEYCODE_F1 + code.substring(3).toInt() - 1)
            code.startsWith("arrow:") -> sendKey(
                when (code.substring(6)) {
                    "up" -> KeyEvent.KEYCODE_DPAD_UP
                    "down" -> KeyEvent.KEYCODE_DPAD_DOWN
                    "left" -> KeyEvent.KEYCODE_DPAD_LEFT
                    else -> KeyEvent.KEYCODE_DPAD_RIGHT
                }
            )
            code == "language" -> {
                prefs.language = core.nextLanguage()
                loadDictionary()
                v.reload()
                toast("Bahasa: ${prefs.language}")
            }
            code == "clipboard" -> showClipboard()
            code == "translate" -> translateText()
            code == "symbols" -> { core.toggleSymbols(); lastSwipeWord = null; v.suggestions = emptyList(); v.reload() }
            code == "symbols_page" -> { core.nextSymbolsPage(); v.reload() }
            code == "emoji" -> showEmoji()
        }
    }

    private fun typeChar(c: Char) {
        val v = view ?: return
        val ch = if (v.shift) c.uppercaseChar() else c
        if (v.ctrl || v.alt) {
            val keyCode = KeyEvent.keyCodeFromString("KEYCODE_${c.uppercaseChar()}")
            if (keyCode != KeyEvent.KEYCODE_UNKNOWN) sendKey(keyCode)
            v.ctrl = false; v.alt = false
        } else {
            commit(ch.toString())
            if (ch.isLetter()) currentWord.append(ch) else endWord()
        }
        lastSwipeWord = null
        v.shift = false
        updateCompletions()
    }

    /** Tampilkan saran kelanjutan untuk kata yang sedang diketik. */
    private fun updateCompletions() {
        val v = view ?: return
        val word = currentWord.toString()
        v.suggestions = if (word.isEmpty()) emptyList() else {
            val cap = word.first().isUpperCase()
            core.complete(word, 3).map { if (cap) it.replaceFirstChar { c -> c.uppercaseChar() } else it }
        }
        v.invalidate()
    }

    private fun commit(s: String) {
        currentInputConnection?.commitText(s, 1)
    }

    private fun endWord() {
        if (currentWord.isNotEmpty()) {
            core.commitWord(currentWord.toString())
            currentWord.clear()
        }
    }

    private fun backspace() {
        val ic = currentInputConnection ?: return
        val sel = ic.getSelectedText(0)
        if (!sel.isNullOrEmpty()) ic.commitText("", 1) else ic.deleteSurroundingText(1, 0)
        if (currentWord.isNotEmpty()) currentWord.deleteCharAt(currentWord.length - 1)
        lastSwipeWord = null
        updateCompletions()
    }

    private fun sendKey(keyCode: Int) {
        val ic = currentInputConnection ?: return
        val v = view
        var meta = 0
        if (v?.ctrl == true) meta = meta or KeyEvent.META_CTRL_ON or KeyEvent.META_CTRL_LEFT_ON
        if (v?.alt == true) meta = meta or KeyEvent.META_ALT_ON or KeyEvent.META_ALT_LEFT_ON
        val t = SystemClock.uptimeMillis()
        ic.sendKeyEvent(KeyEvent(t, t, KeyEvent.ACTION_DOWN, keyCode, 0, meta))
        ic.sendKeyEvent(KeyEvent(t, t, KeyEvent.ACTION_UP, keyCode, 0, meta))
        if (v != null && (v.ctrl || v.alt)) { v.ctrl = false; v.alt = false; v.invalidate() }
    }

    // ---- geser-ketik & saran ----

    override fun onSwipe(words: List<String>) {
        endWord()
        val best = words.first()
        val cased = if (view?.shift == true) best.replaceFirstChar { it.uppercaseChar() } else best
        commit("$cased ")
        core.commitWord(best)
        lastSwipeWord = cased
        view?.let { it.shift = false; it.suggestions = words; it.invalidate() }
    }

    override fun onSuggestion(word: String) {
        if (currentWord.isNotEmpty()) {
            // Melengkapi kata yang sedang diketik: ganti dengan kata saran + spasi.
            currentInputConnection?.deleteSurroundingText(currentWord.length, 0)
            commit("$word ")
            core.commitWord(word)
            currentWord.clear()
            view?.let { it.suggestions = emptyList(); it.invalidate() }
            return
        }
        val prev = lastSwipeWord
        if (prev != null) currentInputConnection?.deleteSurroundingText(prev.length + 1, 0)
        commit("$word ")
        lastSwipeWord = word
    }

    override fun onToolbar(action: String) {
        val v = view ?: return
        when (action) {
            "incognito" -> {
                userIncognito = !userIncognito
                prefs.incognito = userIncognito
                core.setIncognito(userIncognito || autoIncognito)
                toast(if (core.isIncognito()) "Incognito aktif" else "Incognito mati")
                v.invalidate()
            }
            "mode" -> {
                prefs.mode = (prefs.mode + 1) % 5
                core.setMode(prefs.mode)
                v.mode = prefs.mode
                toast(listOf("Lengkap", "Apung", "Dua ibu jari", "Satu tangan (kiri)", "Satu tangan (kanan)")[prefs.mode])
                v.reload()
            }
            "pc" -> {
                prefs.pc = !prefs.pc
                core.setPc(prefs.pc)
                v.pcOn = prefs.pc
                v.keysHeight = keysHeightPx()
                v.reload()
            }
        }
    }

    // ---- papan klip ----

    private fun showClipboard() {
        val v = view ?: return
        val p = ClipboardPanel(
            this, core, v.theme, (v.toolbarHeight + v.keysHeight).toInt(),
            onPasteText = { commit(it) },
            onPasteImage = { pasteImage(it) },
            onBack = { hideClipboard() },
        )
        panel = p
        panelShown = true
        setInputView(p)
    }

    private fun hideClipboard() {
        panel = null
        panelShown = false
        view?.let { setInputView(it) }
    }

    private fun showEmoji() {
        val v = view ?: return
        val p = EmojiPanel(
            this, core, v.theme, (v.toolbarHeight + v.keysHeight).toInt(),
            onPick = { endWord(); commit(it); core.emojiUsed(it); lastSwipeWord = null },
            onBack = { hideClipboard() },
        )
        panelShown = true
        setInputView(p)
    }

    private fun onSystemClip() {
        if (ignoreNextClip) { ignoreNextClip = false; return }
        val clip = clipboard.primaryClip ?: return
        if (clip.itemCount == 0) return
        val item = clip.getItemAt(0)
        val desc = clip.description
        val now = System.currentTimeMillis()
        try {
            if (item.uri != null && desc.filterMimeTypes("image/*") != null) {
                val bytes = contentResolver.openInputStream(item.uri)?.use { it.readBytes() }
                val mime = desc.filterMimeTypes("image/*")!![0]
                if (bytes != null && bytes.size <= 8_000_000) core.copyImage(mime, bytes, now)
            } else if (item.text != null) {
                core.copyText(item.text.toString(), now)
            }
        } catch (e: Exception) {
            // Abaikan klip yang tidak bisa dibaca.
        }
        panel?.refresh()
    }

    /** Tempel gambar: lewat commitContent jika aplikasi mendukung, jika tidak taruh di klip sistem. */
    private fun pasteImage(id: Long) {
        val bytes = core.clipImage(id) ?: return
        val mime = core.clipImageMime(id) ?: "image/png"
        val ext = if (mime.contains("jpeg")) "jpg" else mime.substringAfter('/', "png")
        val dir = File(cacheDir, "clips").apply { mkdirs() }
        val file = File(dir, "clip_$id.$ext").apply { writeBytes(bytes) }
        val uri = FileProvider.getUriForFile(this, "$packageName.fileprovider", file)

        val ic = currentInputConnection
        val info = currentInputEditorInfo
        val supported = info != null && EditorInfoCompat.getContentMimeTypes(info).any {
            ClipDescription.compareMimeTypes(mime, it)
        }
        if (ic != null && info != null && supported) {
            val flags = if (Build.VERSION.SDK_INT >= 25) InputConnectionCompat.INPUT_CONTENT_GRANT_READ_URI_PERMISSION else 0
            val content = InputContentInfoCompat(uri, ClipDescription("gambar", arrayOf(mime)), null)
            if (InputConnectionCompat.commitContent(ic, info, content, flags, null)) return
        }
        ignoreNextClip = true
        clipboard.setPrimaryClip(ClipData.newUri(contentResolver, "gambar", uri))
        toast("Aplikasi ini belum menerima gambar dari keyboard. Gambar disalin ke klip, tempel manual.")
    }

    // ---- terjemahan ----

    private fun translateText() {
        val ic = currentInputConnection ?: return
        val selected = ic.getSelectedText(0)?.toString()
        val before = if (selected.isNullOrEmpty()) ic.getTextBeforeCursor(2000, 0)?.toString() else null
        val source = selected?.takeIf { it.isNotEmpty() } ?: before ?: ""
        if (source.isBlank()) { toast("Tidak ada teks untuk diterjemahkan"); return }
        toast("Menerjemahkan…")
        TranslateClient.translate(source, prefs.translateTo, prefs.endpoint) { r ->
            val out = r.getOrNull()
            if (out == null) {
                toast("Gagal: ${r.exceptionOrNull()?.message}")
                return@translate
            }
            val c = currentInputConnection ?: return@translate
            if (!selected.isNullOrEmpty()) c.commitText(out, 1)
            else { c.deleteSurroundingText(source.length, 0); c.commitText(out, 1) }
        }
    }

    private fun toast(msg: String) = Toast.makeText(this, msg, Toast.LENGTH_SHORT).show()
}
