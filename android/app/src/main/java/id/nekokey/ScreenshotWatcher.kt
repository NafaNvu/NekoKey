package id.nekokey

import android.Manifest
import android.content.ContentUris
import android.content.Context
import android.content.pm.PackageManager
import android.database.ContentObserver
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import androidx.core.content.ContextCompat

/** Mendeteksi screenshot baru lewat MediaStore. Butuh izin baca gambar (diminta di SettingsActivity). */
class ScreenshotWatcher(
    private val ctx: Context,
    private val onShot: (mime: String, bytes: ByteArray) -> Unit,
) {
    private var lastId = -1L
    private val base: Uri = MediaStore.Images.Media.EXTERNAL_CONTENT_URI
    private val observer = object : ContentObserver(Handler(Looper.getMainLooper())) {
        override fun onChange(selfChange: Boolean) {
            check()
        }
    }

    fun start() = ctx.contentResolver.registerContentObserver(base, true, observer)
    fun stop() = ctx.contentResolver.unregisterContentObserver(observer)

    private fun hasPermission(): Boolean {
        val p = if (Build.VERSION.SDK_INT >= 33) Manifest.permission.READ_MEDIA_IMAGES
        else Manifest.permission.READ_EXTERNAL_STORAGE
        return ContextCompat.checkSelfPermission(ctx, p) == PackageManager.PERMISSION_GRANTED
    }

    private fun check() {
        if (!hasPermission()) return
        try {
            val cols = mutableListOf(
                MediaStore.Images.Media._ID,
                MediaStore.Images.Media.DISPLAY_NAME,
                MediaStore.Images.Media.MIME_TYPE,
            )
            if (Build.VERSION.SDK_INT >= 29) cols.add(MediaStore.Images.Media.RELATIVE_PATH)
            val since = (System.currentTimeMillis() / 1000 - 15).toString()
            ctx.contentResolver.query(
                base, cols.toTypedArray(),
                "${MediaStore.Images.Media.DATE_ADDED} >= ?", arrayOf(since),
                "${MediaStore.Images.Media.DATE_ADDED} DESC",
            )?.use { c ->
                while (c.moveToNext()) {
                    val id = c.getLong(0)
                    if (id <= lastId) continue
                    val name = c.getString(1) ?: ""
                    val mime = c.getString(2) ?: "image/png"
                    val rel = if (Build.VERSION.SDK_INT >= 29) c.getString(3) ?: "" else ""
                    val isShot = name.contains("screenshot", true) || rel.contains("screenshot", true)
                    if (!isShot) continue
                    val uri = ContentUris.withAppendedId(base, id)
                    val bytes = ctx.contentResolver.openInputStream(uri)?.use { it.readBytes() } ?: continue
                    if (bytes.isEmpty() || bytes.size > 8_000_000) continue
                    lastId = id
                    onShot(mime, bytes)
                    break
                }
            }
        } catch (e: Exception) {
            // File mungkin belum selesai ditulis; onChange berikutnya akan mencoba lagi.
        }
    }
}
