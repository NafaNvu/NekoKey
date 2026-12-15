package id.nekokey

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.os.SystemClock
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import kotlin.math.abs
import kotlin.math.hypot
import kotlin.random.Random

/** Menggambar keyboard dari data layout Rust, menangani sentuhan, geser-ketik, dan efek tema. */
class NekoKeyboardView(
    context: Context,
    private val core: NekoCore,
    private val listener: Listener,
) : View(context) {

    interface Listener {
        fun onKey(code: String)
        fun onSwipe(words: List<String>)
        fun onSuggestion(word: String)
        fun onToolbar(action: String)
    }

    private class Bubble(var x: Float, var y: Float, val r: Float, val speed: Float, val born: Long)

    private val dp = resources.displayMetrics.density
    private val sp = resources.displayMetrics.scaledDensity
    val toolbarHeight = 44f * dp
    var keysHeight = 230f * dp

    private var keys: List<KeyInfo> = emptyList()
    var theme: ThemeData = ThemeData.parse(core.themeText())
        set(v) {
            field = v
            applyPaint()
            invalidate()
        }
    var shift = false
    var ctrl = false
    var alt = false
    var pcOn = false
    /** 1 = apung: toolbar bisa diseret ke kiri/kanan untuk memindahkan keyboard. */
    var mode = 0
        set(v) {
            field = v
            if (v != 1) floatDx = 0f
            invalidate()
        }
    private var floatDx = 0f
    private var dragging = false
    private var tx0 = 0f
    private var dx0 = 0f
    private val dx get() = if (mode == 1) floatDx else 0f
    var suggestions: List<String> = emptyList()

    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private val text = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER }
    private val trailPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }

    private var pressed: KeyInfo? = null
    private var downX = 0f
    private var downY = 0f
    private var toolbarDown = false
    private var swiping = false
    private val trail = ArrayList<Float>() // x,y berurutan, koordinat area tombol

    private var effectKey: KeyInfo? = null
    private var effectStart = 0L
    private var effectX = 0f
    private var effectY = 0f
    private val bubbles = ArrayList<Bubble>()

    private var repeating = false
    private val repeatBackspace = object : Runnable {
        override fun run() {
            repeating = true
            listener.onKey("backspace")
            postDelayed(this, 55)
        }
    }

    init {
        applyPaint()
    }

    private fun applyPaint() {
        val style = when {
            theme.bold && theme.italic -> Typeface.BOLD_ITALIC
            theme.bold -> Typeface.BOLD
            theme.italic -> Typeface.ITALIC
            else -> Typeface.NORMAL
        }
        text.typeface = when (theme.fontFamily) {
            "sans" -> Typeface.create(Typeface.SANS_SERIF, style)
            "serif" -> Typeface.create(Typeface.SERIF, style)
            "mono" -> Typeface.create(Typeface.MONOSPACE, style)
            else -> Typeface.create(theme.fontFamily, style)
        }
        text.textSize = theme.fontSizeSp * sp
    }

    fun reload() {
        if (width > 0) keys = core.layout(width.toFloat(), keysHeight)
        requestLayout()
        invalidate()
    }

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        setMeasuredDimension(MeasureSpec.getSize(widthSpec), (toolbarHeight + keysHeight).toInt())
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        keys = core.layout(w.toFloat(), keysHeight)
    }

    private fun labelFor(k: KeyInfo) = if (k.isChar && shift) k.label.uppercase() else k.label

    private fun isActive(k: KeyInfo) =
        (k.code == "shift" && shift) || (k.code == "ctrl" && ctrl) || (k.code == "alt" && alt)

    private fun baseline(cy: Float) = cy - (text.descent() + text.ascent()) / 2f

    override fun onDraw(c: Canvas) {
        c.drawColor(theme.background)
        drawToolbar(c)
        c.save()
        c.translate(dx, toolbarHeight)
        val radius = theme.keyRadiusDp * dp
        val gap = 3f * dp
        for (k in keys) {
            val r = RectF(k.x + gap, k.y + gap, k.x + k.w - gap, k.y + k.h - gap)
            fill.color = if (k === pressed) theme.keyPressed else theme.key
            c.drawRoundRect(r, radius, radius, fill)
            text.color = if (isActive(k)) theme.accent else theme.keyText
            c.drawText(labelFor(k), r.centerX(), baseline(r.centerY()), text)
        }

        val now = SystemClock.uptimeMillis()
        var animating = false

        val ek = effectKey
        if (ek != null && theme.pressEffect != "none") {
            val t = (now - effectStart) / 350f
            if (t < 1f) {
                animating = true
                val alpha = ((1f - t) * 160).toInt()
                if (theme.pressEffect == "ripple") {
                    fill.color = (theme.accent and 0x00FFFFFF) or (alpha shl 24)
                    c.drawCircle(effectX, effectY, ek.w * 0.7f * t, fill)
                } else {
                    stroke.color = (theme.accent and 0x00FFFFFF) or (alpha shl 24)
                    stroke.strokeWidth = 3f * dp
                    c.drawRoundRect(
                        RectF(ek.x + gap, ek.y + gap, ek.x + ek.w - gap, ek.y + ek.h - gap),
                        radius, radius, stroke,
                    )
                }
            } else effectKey = null
        }

        val it = bubbles.iterator()
        while (it.hasNext()) {
            val b = it.next()
            val t = (now - b.born) / 800f
            if (t >= 1f) { it.remove(); continue }
            b.y -= b.speed
            fill.color = (theme.accent and 0x00FFFFFF) or (((1f - t) * 140).toInt() shl 24)
            c.drawCircle(b.x, b.y, b.r, fill)
            animating = true
        }

        if (swiping && trail.size >= 4) {
            trailPaint.color = (theme.accent and 0x00FFFFFF) or (0xB0 shl 24)
            trailPaint.strokeWidth = 5f * dp
            var i = 2
            while (i < trail.size) {
                c.drawLine(trail[i - 2], trail[i - 1], trail[i], trail[i + 1], trailPaint)
                i += 2
            }
        }

        val pk = pressed
        if (pk != null && pk.isChar && theme.popupPreview && !swiping) {
            val bw = pk.w * 1.3f
            val bh = 38f * dp
            val left = (pk.x + pk.w / 2f - bw / 2f).coerceIn(0f, width - bw)
            val top = pk.y - bh - 4f * dp
            fill.color = theme.accent
            c.drawRoundRect(RectF(left, top, left + bw, top + bh), radius, radius, fill)
            text.color = theme.background
            c.drawText(labelFor(pk), left + bw / 2f, baseline(top + bh / 2f), text)
        }
        c.restore()
        if (animating) postInvalidateOnAnimation()
    }

    private val toolButtons = listOf("🕶" to "incognito", "⌨" to "mode", "PC" to "pc")

    private fun drawToolbar(c: Canvas) {
        val bw = toolbarHeight
        val saved = text.textSize
        text.textSize = 15f * sp
        for ((i, b) in toolButtons.withIndex()) {
            val on = (b.second == "incognito" && core.isIncognito()) || (b.second == "pc" && pcOn)
            text.color = if (on) theme.accent else theme.keyText
            c.drawText(b.first, i * bw + bw / 2f, baseline(toolbarHeight / 2f), text)
        }
        if (mode == 1) {
            text.color = theme.keyText
            c.drawText("⇔", width - bw / 2f, baseline(toolbarHeight / 2f), text)
        }
        val sx = bw * toolButtons.size
        val cell = (width - sx - (if (mode == 1) bw else 0f)) / 3f
        text.color = theme.keyText
        for (i in 0 until 3) {
            val s = suggestions.getOrNull(i) ?: continue
            c.drawText(s, sx + cell * i + cell / 2f, baseline(toolbarHeight / 2f), text)
        }
        text.textSize = saved
    }

    private fun hit(x: Float, y: Float) = keys.firstOrNull { it.rect.contains(x, y) }

    override fun onTouchEvent(ev: MotionEvent): Boolean {
        val kx = ev.x - dx // koordinat x di area tombol
        when (ev.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                if (ev.y < toolbarHeight) {
                    toolbarDown = true
                    dragging = false
                    tx0 = ev.x
                    dx0 = floatDx
                    return true
                }
                toolbarDown = false
                val y = ev.y - toolbarHeight
                downX = kx
                downY = y
                swiping = false
                trail.clear()
                trail.add(kx); trail.add(y)
                pressed = hit(kx, y)
                pressed?.let { k ->
                    if (theme.haptic) performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    effectKey = k; effectStart = SystemClock.uptimeMillis()
                    effectX = kx; effectY = y
                    if (theme.bubbleParticles) spawnBubbles(kx, y)
                    if (k.code == "backspace") { repeating = false; postDelayed(repeatBackspace, 400) }
                }
                invalidate()
            }
            MotionEvent.ACTION_MOVE -> {
                if (toolbarDown) {
                    if (mode == 1) {
                        if (abs(ev.x - tx0) > 12f * dp) dragging = true
                        if (dragging) {
                            floatDx = (dx0 + ev.x - tx0).coerceIn(-0.1f * width, 0.1f * width)
                            invalidate()
                        }
                    }
                    return true
                }
                val y = ev.y - toolbarHeight
                trail.add(kx); trail.add(y)
                val start = pressed
                if (!swiping && start != null && start.isChar &&
                    hypot(kx - downX, y - downY) > 24f * dp
                ) {
                    swiping = true
                    pressed = null
                }
                invalidate()
            }
            MotionEvent.ACTION_UP -> {
                removeCallbacks(repeatBackspace)
                if (toolbarDown) {
                    toolbarDown = false
                    if (!dragging) handleToolbarTap(ev.x)
                    dragging = false
                    return true
                }
                val y = ev.y - toolbarHeight
                if (swiping) {
                    if (trail.size >= 12) {
                        val words = core.swipe(trail.toFloatArray(), width.toFloat(), keysHeight, 3)
                        if (words.isNotEmpty()) listener.onSwipe(words)
                    }
                } else {
                    val k = pressed
                    if (k != null && hit(kx, y) === k) {
                        if (k.code == "backspace") { if (!repeating) listener.onKey(k.code) }
                        else listener.onKey(k.code)
                    }
                }
                repeating = false
                swiping = false
                pressed = null
                trail.clear()
                invalidate()
            }
            MotionEvent.ACTION_CANCEL -> {
                removeCallbacks(repeatBackspace)
                repeating = false; swiping = false; pressed = null; toolbarDown = false
                trail.clear()
                invalidate()
            }
        }
        return true
    }

    private fun handleToolbarTap(x: Float) {
        val sx = toolbarHeight * toolButtons.size
        if (x < sx) {
            val i = (x / toolbarHeight).toInt().coerceIn(0, toolButtons.size - 1)
            listener.onToolbar(toolButtons[i].second)
        } else {
            val handle = if (mode == 1) toolbarHeight else 0f
            if (x > width - handle) return
            val cell = (width - sx - handle) / 3f
            val i = ((x - sx) / cell).toInt().coerceIn(0, 2)
            suggestions.getOrNull(i)?.let { listener.onSuggestion(it) }
        }
    }

    private fun spawnBubbles(x: Float, y: Float) {
        val now = SystemClock.uptimeMillis()
        repeat(3) {
            bubbles.add(
                Bubble(
                    x + Random.nextFloat() * 24f * dp - 12f * dp,
                    y,
                    (4f + Random.nextFloat() * 5f) * dp,
                    (1.2f + Random.nextFloat() * 1.8f) * dp,
                    now,
                )
            )
        }
    }
}
