package id.nekokey

import android.Manifest
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.view.inputmethod.InputMethodManager
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast

/** Pengaturan sederhana tanpa layout XML. Perubahan dipakai service saat kolom teks berikutnya dibuka. */
class SettingsActivity : android.app.Activity() {

    private lateinit var prefs: Prefs
    private lateinit var scratch: NekoCore // hanya untuk validasi/pratinjau tema

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        prefs = Prefs(this)
        scratch = NekoCore()
        val dp = resources.displayMetrics.density
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding((16 * dp).toInt(), (16 * dp).toInt(), (16 * dp).toInt(), (16 * dp).toInt())
        }

        fun label(t: String) = TextView(this).apply { text = t; setPadding(0, (14 * dp).toInt(), 0, 0) }
        fun button(t: String, onClick: () -> Unit) = Button(this).apply { text = t; isAllCaps = false; setOnClickListener { onClick() } }

        root.addView(TextView(this).apply { text = "NekoKey"; textSize = 26f })
        root.addView(button("1. Aktifkan NekoKey") { startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)) })
        root.addView(button("2. Pilih NekoKey sebagai keyboard") {
            (getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager).showInputMethodPicker()
        })
        root.addView(button("3. Izinkan akses screenshot (papan klip)") {
            val p = if (Build.VERSION.SDK_INT >= 33) Manifest.permission.READ_MEDIA_IMAGES
            else Manifest.permission.READ_EXTERNAL_STORAGE
            requestPermissions(arrayOf(p), 1)
        })

        root.addView(label("Bahasa"))
        val langs = scratch.languages()
        root.addView(spinner(langs.map { it.second }, langs.indexOfFirst { it.first == prefs.language }) { prefs.language = langs[it].first })

        root.addView(label("Mode"))
        root.addView(spinner(listOf("Lengkap", "Apung", "Dua ibu jari", "Satu tangan (kiri)", "Satu tangan (kanan)"), prefs.mode) { prefs.mode = it })

        root.addView(Switch(this).apply {
            text = "Keyboard PC (F1–F12, Ctrl, Alt, panah)"
            isChecked = prefs.pc
            setOnCheckedChangeListener { _, on -> prefs.pc = on }
        })
        root.addView(Switch(this).apply {
            text = "Mode incognito"
            isChecked = prefs.incognito
            setOnCheckedChangeListener { _, on -> prefs.incognito = on }
        })

        root.addView(label("Tema (pilih preset lalu ubah teksnya)"))
        val themeBox = EditText(this).apply {
            setText(if (prefs.themeText.isNotBlank()) prefs.themeText else scratch.themeText())
            textSize = 12f
            setHorizontallyScrolling(false)
        }
        val presets = scratch.presetNames()
        root.addView(spinner(listOf("Pilih preset…") + presets, 0) { i ->
            if (i > 0) {
                scratch.loadPreset(presets[i - 1])
                themeBox.setText(scratch.themeText())
            }
        })
        root.addView(themeBox)
        root.addView(button("Terapkan tema") {
            val err = scratch.setThemeText(themeBox.text.toString())
            if (err.isEmpty()) {
                prefs.themeText = themeBox.text.toString()
                toast("Tema disimpan")
            } else toast(err)
        })

        root.addView(label("Terjemah ke (kode bahasa, mis. en, id, de)"))
        root.addView(EditText(this).apply {
            setText(prefs.translateTo)
            setSingleLine()
            setOnFocusChangeListener { _, focus -> if (!focus) prefs.translateTo = text.toString().trim().ifEmpty { "en" } }
        })
        root.addView(label("Endpoint LibreTranslate"))
        root.addView(EditText(this).apply {
            setText(prefs.endpoint)
            setSingleLine()
            setOnFocusChangeListener { _, focus -> if (!focus) prefs.endpoint = text.toString().trim() }
        })

        root.addView(label("Privasi"))
        root.addView(button("Hapus kata yang dipelajari, emoji terbaru & papan klip") {
            java.io.File(filesDir, "state.bin").delete()
            java.io.File(filesDir, "state.txt").delete()
            prefs.wipeRequested = true
            toast("Dihapus. Berlaku saat keyboard dibuka berikutnya.")
        })

        setContentView(ScrollView(this).apply { addView(root) })
    }

    override fun onDestroy() {
        scratch.close()
        super.onDestroy()
    }

    private fun spinner(items: List<String>, selected: Int, onSelect: (Int) -> Unit) = Spinner(this).apply {
        adapter = ArrayAdapter(this@SettingsActivity, android.R.layout.simple_spinner_dropdown_item, items)
        if (selected >= 0) setSelection(selected)
        var first = true
        onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(p: AdapterView<*>?, v: View?, pos: Int, id: Long) {
                if (first) { first = false; return }
                onSelect(pos)
            }
            override fun onNothingSelected(p: AdapterView<*>?) {}
        }
    }

    private fun toast(m: String) = Toast.makeText(this, m, Toast.LENGTH_SHORT).show()
}
