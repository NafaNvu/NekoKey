package id.nekokey

import android.content.Context
import android.view.Gravity
import android.widget.Button
import android.widget.GridLayout
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** Panel emoji dengan tab kategori dan daftar "Terbaru". */
class EmojiPanel(
    context: Context,
    private val core: NekoCore,
    private val theme: ThemeData,
    heightPx: Int,
    private val onPick: (String) -> Unit,
    private val onBack: () -> Unit,
) : LinearLayout(context) {

    private val dp = resources.displayMetrics.density
    private val columns = 8
    private val grid = GridLayout(context).apply { columnCount = columns }
    private var selected = 1 // mulai dari kategori pertama, bukan "Terbaru"

    init {
        orientation = VERTICAL
        setBackgroundColor(theme.background)
        layoutParams = LayoutParams(LayoutParams.MATCH_PARENT, heightPx)

        val tabs = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL }
        tabs.addView(Button(context).apply {
            text = "←"
            isAllCaps = false
            minWidth = 0
            minimumWidth = 0
            setTextColor(theme.keyText)
            setBackgroundColor(theme.key)
            setOnClickListener { onBack() }
        })
        val cats = core.emojiCategories()
        for ((i, c) in cats.withIndex()) {
            tabs.addView(TextView(context).apply {
                text = c.first
                textSize = 22f
                setPadding((12 * dp).toInt(), 0, (12 * dp).toInt(), 0)
                setOnClickListener { selected = i; fill() }
            })
        }
        val tabScroll = HorizontalScrollView(context).apply { addView(tabs) }
        addView(tabScroll, LayoutParams(LayoutParams.MATCH_PARENT, (44 * dp).toInt()))

        val scroll = ScrollView(context).apply { addView(grid) }
        addView(scroll, LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f))
        fill()
    }

    private fun fill() {
        grid.removeAllViews()
        val cell = resources.displayMetrics.widthPixels / columns
        val list = core.emojiList(selected)
        if (list.isEmpty()) {
            grid.addView(TextView(context).apply {
                text = "Belum ada emoji terbaru"
                setTextColor(theme.keyText)
                setPadding((12 * dp).toInt(), (16 * dp).toInt(), 0, 0)
            })
            return
        }
        for (e in list) {
            grid.addView(
                TextView(context).apply {
                    text = e
                    textSize = 24f
                    gravity = Gravity.CENTER
                    setOnClickListener { onPick(e) }
                },
                GridLayout.LayoutParams().apply {
                    width = cell
                    height = (44 * dp).toInt()
                },
            )
        }
    }
}
