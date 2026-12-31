// Blue Eel's one screen on Android: the web view Dioxus draws in, and what
// only Android's own code can do for it (sparkhill decision 0009). dx builds
// this file in place of its own (Dioxus.toml).
package dev.dioxus.main

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.system.Os
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

typealias BuildConfig = com.jimhillr.ajm4nd0cm.BuildConfig

class MainActivity : WryActivity() {
    // Its way of going back is for a web view with pages of its own, and
    // Android 16 no longer sends it the button.
    override val handleBackNavigation = false

    private var page: WebView? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        // Before Blue Eel starts: where it keeps its file
        // (src/native/kept_file.rs). Android never backs this folder up.
        Os.setenv("BLUE_EEL_FOLDER", noBackupFilesDir.absolutePath, true)
        super.onCreate(savedInstanceState)

        // Android draws an app behind the clock, the camera and the
        // keyboard, so the page keeps clear of them.
        val content = findViewById<View>(android.R.id.content)
        ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
            val taken = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or
                    WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime()
            )
            view.setPadding(taken.left, taken.top, taken.right, taken.bottom)
            WindowInsetsCompat.CONSUMED
        }

        // The page goes back (src/native/back.rs). Until it can, Back leaves.
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                val shown = page ?: return leave()
                shown.evaluateJavascript("window.blueEelBack?.() === true") { heard ->
                    if (heard != "true") leave()
                }
            }
        })
    }

    override fun onWebViewCreate(webView: WebView) {
        page = webView
        // Only Blue Eel's own page is ever in this web view.
        webView.addJavascriptInterface(ForThePage(), "BlueEelAndroid")
    }

    /** Shows the home screen, with Blue Eel still open behind it. */
    private fun leave() {
        moveTaskToBack(true)
    }

    /** What the page may ask of Android. It is called on another thread. */
    private inner class ForThePage {
        @JavascriptInterface
        fun leave() = runOnUiThread { this@MainActivity.leave() }

        /** Opens a website or a letter to write in the tablet's own app. */
        @JavascriptInterface
        fun open(address: String) = runOnUiThread {
            val uri = Uri.parse(address)
            val action = when (uri.scheme) {
                "https" -> Intent.ACTION_VIEW
                "mailto" -> Intent.ACTION_SENDTO
                else -> return@runOnUiThread
            }
            try {
                startActivity(Intent(action, uri).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            } catch (_: ActivityNotFoundException) {
                // No browser or mail app: nothing opens, as on a computer.
            }
        }
    }
}
