package id.nekokey

import android.os.Handler
import android.os.Looper
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

/** Klien HTTP ke endpoint LibreTranslate. Format permintaan/balasan diurus Rust. */
object TranslateClient {
    private val main = Handler(Looper.getMainLooper())

    fun translate(text: String, to: String, endpoint: String, done: (Result<String>) -> Unit) {
        thread {
            val result = try {
                val body = NekoNative.nativeTranslateBody(text, "", to)
                val conn = URL(endpoint).openConnection() as HttpURLConnection
                conn.requestMethod = "POST"
                conn.connectTimeout = 8000
                conn.readTimeout = 12000
                conn.doOutput = true
                conn.setRequestProperty("Content-Type", "application/json")
                conn.outputStream.use { it.write(body.toByteArray()) }
                val stream = if (conn.responseCode in 200..299) conn.inputStream else conn.errorStream
                val resp = stream.bufferedReader().use { it.readText() }
                val parsed = NekoNative.nativeParseTranslation(resp)
                if (parsed.startsWith("OK\t")) Result.success(parsed.substring(3))
                else Result.failure(Exception(parsed.substringAfter('\t')))
            } catch (e: Exception) {
                Result.failure(e)
            }
            main.post { done(result) }
        }
    }
}
