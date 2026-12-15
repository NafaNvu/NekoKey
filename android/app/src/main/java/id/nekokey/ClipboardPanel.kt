package id.nekokey

import android.content.Context
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Typeface
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** Panel papan klip: tempel teks/gambar, pin, hapus. */
class ClipboardPanel(
    context: Context,
    private val core: NekoCore,
    private val theme: ThemeData,
    private val heightPx: Int,
    private val onPasteText: (String) -> Unit,
    private val onPasteImage: (Long) -> Unit,
    private val onBack: () -> Unit,
) : LinearLayout(context) {

    private val dp = resources.displayMetrics.density
    private val list = LinearLayout(context).apply { orientation = VERTICAL }

    init {
        orientation = VERTICAL
        setBackgroundColor(theme.background)
        layoutParams = LayoutParams(LayoutParams.MATCH_PARENT, heightPx)

        val header = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL }
        header.addView(button("←") { onBack() })
        header.addView(
            TextView(context).apply {
                this.text = "Papan klip"
                setTextColor(theme.keyText)
                typeface = Typeface.DEFAULT_BOLD
                setPadding((8 * dp).toInt(), 0, 0, 0)
            },
            LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f),
        )
        header.addView(button("Hapus semua") { core.clipClearUnpinned(); refresh() })
        addView(header, LayoutParams(LayoutParams.MATCH_PARENT, (44 * dp).toInt()))

        val scroll = ScrollView(context)
        scroll.addView(list)
        addView(scroll, LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f))
        refresh()
    }

    private fun button(label: String, onClick: () -> Unit) = Button(context).apply {
        this.text = label
        isAllCaps = false
        setTextColor(theme.keyText)
        setBackgroundColor(theme.key)
        minWidth = 0
        minimumWidth = 0
        setOnClickListener { onClick() }
    }

    fun refresh() {
        core.clipPurge(System.currentTimeMillis())
        list.removeAllViews()
        val items = core.clipList(System.currentTimeMillis())
        if (items.isEmpty()) {
            list.addView(TextView(context).apply {
                this.text = "Belum ada isi. Salin teks atau ambil screenshot."
                setTextColor(theme.keyText)
                setPadding((12 * dp).toInt(), (16 * dp).toInt(), 0, 0)
            })
            return
        }
        for (e in items) list.addView(row(e))
    }

    private fun row(e: ClipEntry): View {
        val row = LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setBackgroundColor(theme.key)
            setPadding((8 * dp).toInt(), (6 * dp).toInt(), (8 * dp).toInt(), (6 * dp).toInt())
            val lp = LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT)
            lp.setMargins((6 * dp).toInt(), (3 * dp).toInt(), (6 * dp).toInt(), (3 * dp).toInt())
            layoutParams = lp
        }
        val isImage = e.kind != "text"
        if (isImage) {
            val bytes = core.clipImage(e.id)
            if (bytes != null) {
                val opts = BitmapFactory.Options().apply { inSampleSize = 4 }
                val bmp = BitmapFactory.decodeByteArray(bytes, 0, bytes.size, opts)
                if (bmp != null) {
                    row.addView(ImageView(context).apply { setImageBitmap(bmp) },
                        LayoutParams((56 * dp).toInt(), (56 * dp).toInt()))
                }
            }
        }
        val label = when (e.kind) {
            "screenshot" -> "📷 Screenshot (sementara)"
            "image" -> "🖼 Gambar"
            else -> e.preview
        }
        row.addView(
            TextView(context).apply {
                this.text = label
                maxLines = 2
                setTextColor(theme.keyText)
                setPadding((8 * dp).toInt(), 0, (8 * dp).toInt(), 0)
            },
            LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f),
        )
        row.addView(small(if (e.pinned) "📌" else "📍") { core.clipPin(e.id, !e.pinned); refresh() })
        row.addView(small("✕") { core.clipDelete(e.id); refresh() })
        row.setOnClickListener {
            if (isImage) onPasteImage(e.id) else core.clipText(e.id)?.let(onPasteText)
        }
        return row
    }

    private fun small(label: String, onClick: () -> Unit) = TextView(context).apply {
        this.text = label
        textSize = 18f
        setTextColor(if (label == "📌") Color.YELLOW else theme.keyText)
        setPadding((10 * dp).toInt(), (6 * dp).toInt(), (10 * dp).toInt(), (6 * dp).toInt())
        setOnClickListener { onClick() }
    }
}
