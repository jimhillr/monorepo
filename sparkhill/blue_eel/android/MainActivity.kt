// Blue Eel's one screen on Android: the web view Dioxus draws in, and what
// only Android's own code can do for it (sparkhill decision 0009). dx builds
// this file in place of its own (Dioxus.toml).
package dev.dioxus.main

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.provider.DocumentsContract
import android.system.Os
import android.util.Base64
import android.util.Log
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts.StartActivityForResult
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import java.util.concurrent.atomic.AtomicReference
import kotlin.concurrent.thread

typealias BuildConfig = com.jimhillr.ajm4nd0cm.BuildConfig

class MainActivity : WryActivity() {
    // Its way of going back is for a web view with pages of its own, and
    // Android 16 no longer sends it the button.
    override val handleBackNavigation = false

    private var page: WebView? = null

    /** What the browser opened the app with, until the page takes it. */
    private val returned = AtomicReference<String?>()

    /** The file being saved, until the person has said where. */
    private val saving = AtomicReference<ByteArray?>()

    private val where = registerForActivityResult(StartActivityForResult()) { answer ->
        save(answer.data?.data, saving.getAndSet(null))
    }

    /** Leaves the browser when it stays on the page that signed it out. */
    private val forward = Runnable {
        Log.w("BlueEel", "the browser stayed after signing out")
        startActivity(Intent(this, MainActivity::class.java))
    }
    private val soon by lazy { Handler(mainLooper) }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Before Blue Eel starts: where it keeps its file
        // (src/native/kept_file.rs). Android never backs this folder up.
        Os.setenv("BLUE_EEL_FOLDER", noBackupFilesDir.absolutePath, true)
        super.onCreate(savedInstanceState)
        // Opened again from the list of open apps, or by Android after it
        // closed the app, the intent is an old one.
        val old = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (savedInstanceState == null && !old) back(intent)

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

    override fun onResume() {
        super.onResume()
        soon.removeCallbacks(forward)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        back(intent)
    }

    /** Keeps the address a sign-in came back with for src/native/app_link.rs. */
    private fun back(intent: Intent) {
        if (intent.action != Intent.ACTION_VIEW) return
        returned.set(intent.dataString ?: return)
        page?.evaluateJavascript("window.blueEelReturned?.()", null)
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

    /** Writes `file` to the new, empty document `to`, and tells the page. */
    private fun save(to: Uri?, file: ByteArray?) = thread {
        val done = to != null && file != null && try {
            contentResolver.openOutputStream(to)?.use { it.write(file) } != null
        } catch (_: Exception) {
            false
        }
        // Android closed Blue Eel meanwhile, or there was no room.
        if (to != null && !done) try {
            DocumentsContract.deleteDocument(contentResolver, to)
        } catch (_: Exception) {
            // It stays, empty.
        }
        runOnUiThread { page?.evaluateJavascript("window.blueEelSaved?.($done)", null) }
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

        /**
         * Opens a sign-in page in the tablet's browser, over the app where
         * the browser can do that (a Custom Tab), so none is left behind.
         * False when there is no browser. The page that signs the browser
         * out has nothing to show, and a browser may not open an app for a
         * page nobody touched, so Blue Eel comes back by itself then.
         */
        @JavascriptInterface
        fun signIn(address: String): Boolean {
            val uri = Uri.parse(address)
            // The emulator's test has a pretend one on this device.
            val pretend = BuildConfig.DEBUG && uri.scheme == "http" && uri.host == "127.0.0.1"
            if (uri.scheme != "https" && !pretend) return false
            val overTheApp = Bundle().apply { putBinder("android.support.customtabs.extra.SESSION", null) }
            return try {
                startActivity(Intent(Intent.ACTION_VIEW, uri).putExtras(overTheApp))
                if (uri.path == "/v2/logout") soon.postDelayed(forward, 10_000)
                true
            } catch (_: ActivityNotFoundException) {
                false
            }
        }

        /** What the app was opened with, once. */
        @JavascriptInterface
        fun returned(): String? = this@MainActivity.returned.getAndSet(null)

        /** Asks where to save `data`, base64, as the file `name`. */
        @JavascriptInterface
        fun save(name: String, type: String, data: String) = runOnUiThread {
            saving.set(Base64.decode(data, Base64.DEFAULT))
            val asks = Intent(Intent.ACTION_CREATE_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE)
                .setType(type)
                .putExtra(Intent.EXTRA_TITLE, name)
            try {
                where.launch(asks)
            } catch (_: ActivityNotFoundException) {
                save(null, saving.getAndSet(null))
            }
        }
    }
}
