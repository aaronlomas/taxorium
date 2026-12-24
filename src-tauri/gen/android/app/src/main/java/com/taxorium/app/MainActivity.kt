package com.taxorium.app

import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

class MainActivity : TauriActivity() {
    private var appWebView: WebView? = null

    inner class SafeAreaBridge {
        @Volatile var topInset: Int = 0
        @Volatile var bottomInset: Int = 0
        @Volatile var leftInset: Int = 0
        @Volatile var rightInset: Int = 0

        @JavascriptInterface
        fun getTop(): Int = topInset

        @JavascriptInterface
        fun getBottom(): Int = bottomInset

        @JavascriptInterface
        fun getLeft(): Int = leftInset

        @JavascriptInterface
        fun getRight(): Int = rightInset

        @JavascriptInterface
        fun getDensity(): Float = resources.displayMetrics.density

        @JavascriptInterface
        fun setDarkMode(dark: Boolean) {
            runOnUiThread {
                val controller = WindowCompat.getInsetsController(
                    this@MainActivity.window,
                    this@MainActivity.window.decorView
                )
                val lightBars = !dark
                controller.isAppearanceLightStatusBars = lightBars
                controller.isAppearanceLightNavigationBars = lightBars
            }
        }
    }

    private val safeAreaBridge = SafeAreaBridge()

    private val safeAreaScript = """
        (function () {
            function applySafeArea() {
                var bridge = window.TaxoriumSafeArea;
                var root = document.documentElement;
                if (!bridge || !root) return;
                var density = Number(bridge.getDensity()) || 1;
                root.style.setProperty('--safe-top', (Number(bridge.getTop()) / density) + 'px');
                root.style.setProperty('--safe-bottom', (Number(bridge.getBottom()) / density) + 'px');
                root.style.setProperty('--safe-left', (Number(bridge.getLeft()) / density) + 'px');
                root.style.setProperty('--safe-right', (Number(bridge.getRight()) / density) + 'px');
            }
            window.__taxoriumApplySafeArea = applySafeArea;
            if (document.readyState === 'loading') {
                document.addEventListener('DOMContentLoaded', applySafeArea);
            } else {
                applySafeArea();
            }
            window.addEventListener('load', applySafeArea);
            window.addEventListener('resize', applySafeArea);
        })();
    """.trimIndent()

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        appWebView = webView
        webView.addJavascriptInterface(safeAreaBridge, "TaxoriumSafeArea")

        if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
            WebViewCompat.addDocumentStartJavaScript(webView, safeAreaScript, setOf("*"))
        }

        ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
            )
            val ime = insets.getInsets(WindowInsetsCompat.Type.ime())
            safeAreaBridge.topInset = bars.top
            safeAreaBridge.leftInset = bars.left
            safeAreaBridge.rightInset = bars.right
            // Con el teclado abierto, el contenido debe quedar por encima de él.
            safeAreaBridge.bottomInset = maxOf(bars.bottom, ime.bottom)
            view.post { dispatchSafeArea() }
            insets
        }
        ViewCompat.requestApplyInsets(webView)
    }

    private fun dispatchSafeArea() {
        // Se aplica directo desde el bridge para que funcione incluso si el
        // WebView no soporta scripts al inicio del documento.
        appWebView?.evaluateJavascript(
            """
            (function () {
                var bridge = window.TaxoriumSafeArea;
                var root = document.documentElement;
                if (!bridge || !root) return;
                var density = Number(bridge.getDensity()) || 1;
                root.style.setProperty('--safe-top', (Number(bridge.getTop()) / density) + 'px');
                root.style.setProperty('--safe-bottom', (Number(bridge.getBottom()) / density) + 'px');
                root.style.setProperty('--safe-left', (Number(bridge.getLeft()) / density) + 'px');
                root.style.setProperty('--safe-right', (Number(bridge.getRight()) / density) + 'px');
            })();
            """.trimIndent(),
            null
        )
    }
}
