package id.nekokey

/** Deklarasi fungsi JNI. Implementasinya ada di nekokey-core/src/jni_bridge.rs. */
object NekoNative {
    init {
        System.loadLibrary("nekokey_core")
    }

    external fun nativeNew(): Long
    external fun nativeFree(h: Long)
    external fun nativeLanguages(): String
    external fun nativeSetLanguage(h: Long, code: String): Boolean
    external fun nativeNextLanguage(h: Long): String
    external fun nativeLanguage(h: Long): String
    external fun nativeSetMode(h: Long, mode: Int)
    external fun nativeSetPc(h: Long, on: Boolean)
    external fun nativeSetIncognito(h: Long, on: Boolean)
    external fun nativeIsIncognito(h: Long): Boolean
    external fun nativeLayout(h: Long, w: Float, kbH: Float): String
    external fun nativeThemeText(h: Long): String
    external fun nativeSetThemeText(h: Long, text: String): String
    external fun nativePresetNames(): String
    external fun nativeLoadPreset(h: Long, name: String): Boolean
    external fun nativeSwipe(h: Long, xy: FloatArray, w: Float, kbH: Float, limit: Int): String
    external fun nativeLoadDictionary(h: Long, text: String)
    external fun nativeCommitWord(h: Long, word: String)
    external fun nativeCopyText(h: Long, text: String, now: Long): Long
    external fun nativeCopyImage(h: Long, mime: String, data: ByteArray, now: Long): Long
    external fun nativeScreenshot(h: Long, mime: String, data: ByteArray, now: Long): Long
    external fun nativeClipList(h: Long, now: Long, query: String): String
    external fun nativeClipText(h: Long, id: Long): String?
    external fun nativeClipImage(h: Long, id: Long): ByteArray?
    external fun nativeClipImageMime(h: Long, id: Long): String?
    external fun nativeClipPin(h: Long, id: Long, pinned: Boolean)
    external fun nativeClipDelete(h: Long, id: Long)
    external fun nativeClipClearUnpinned(h: Long)
    external fun nativeClipPurge(h: Long, now: Long)
    external fun nativeTranslateBody(text: String, from: String, to: String): String
    external fun nativeParseTranslation(json: String): String
    external fun nativeToggleSymbols(h: Long)
    external fun nativeNextSymbolsPage(h: Long)
    external fun nativeInSymbols(h: Long): Boolean
    external fun nativeEmojiCategories(): String
    external fun nativeEmojiList(h: Long, idx: Int): String
    external fun nativeEmojiUsed(h: Long, emoji: String)
    external fun nativeExportState(h: Long): String
    external fun nativeImportState(h: Long, text: String): Int
    external fun nativeWipe(h: Long)
    external fun nativeComplete(h: Long, prefix: String, limit: Int): String
}
