package com.scentkeep.app

import android.app.Activity
import android.app.Dialog
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.webkit.CookieManager
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebStorage
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.LinearLayout
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONTokener

private const val PARFUMO = "https://www.parfumo.com/"
private const val CHECK_SESSION =
    "Open Parfumo in Settings, complete any browser check, and save the session before trying again."

@InvokeArg
internal class FragrancePageArgs {
    lateinit var url: String
}

private fun isFragrancePage(url: Uri): Boolean {
    if (url.scheme != "https" || url.host !in listOf("www.parfumo.com", "parfumo.com") ||
        url.port !in listOf(-1, 443) || url.userInfo != null) return false
    val path = url.pathSegments
    return url.path == "/s_perfumes.php" || (path.size == 3 && path.first() == "Perfumes")
}

@TauriPlugin
class ParfumoPlugin(private val host: Activity) : Plugin(host) {
    private fun createBrowser() = WebView(host).apply {
        settings.javaScriptEnabled = true
        settings.domStorageEnabled = true
        settings.allowFileAccess = false
        settings.allowContentAccess = false
    }

    @Command
    fun openLogin(invoke: Invoke) = host.runOnUiThread {
        val dialog = Dialog(host, android.R.style.Theme_Material_Light_NoActionBar)
        val content = LinearLayout(host).apply { orientation = LinearLayout.VERTICAL }
        val browser = createBrowser().apply {
            webViewClient = object : WebViewClient() {
                override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                    return request.url.scheme != "https"
                }
            }
        }
        content.addView(Button(host).apply {
            isSoundEffectsEnabled = false
            text = "Return to Scentkeep"
            setOnClickListener { dialog.dismiss() }
        })
        content.addView(browser, LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f))
        dialog.setContentView(content)
        dialog.setOnDismissListener {
            browser.stopLoading()
            content.removeView(browser)
            browser.destroy()
            CookieManager.getInstance().flush()
            invoke.resolve()
        }
        dialog.show()
        browser.loadUrl(PARFUMO)
    }

    @Command
    fun readFragrancePage(invoke: Invoke) = host.runOnUiThread {
        val url = try {
            Uri.parse(invoke.parseArgs(FragrancePageArgs::class.java).url)
        } catch (_: Exception) {
            invoke.reject("Invalid Parfumo page URL.")
            return@runOnUiThread
        }
        if (!isFragrancePage(url)) {
            invoke.reject("Choose a Parfumo fragrance or search page.")
            return@runOnUiThread
        }

        // Use the app's WebView CookieManager, which already holds the sign-in session.
        val browser = createBrowser()
        val handler = Handler(Looper.getMainLooper())
        var completed = false
        fun finish(body: String? = null, error: String? = null) {
            if (completed) return
            completed = true
            handler.removeCallbacksAndMessages(null)
            handler.post {
                browser.stopLoading()
                browser.destroy()
                if (error != null) invoke.reject(error)
                else invoke.resolve(JSObject().apply { put("body", body) })
            }
        }

        browser.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                if (!request.isForMainFrame || isFragrancePage(request.url)) return false
                finish(error = "Parfumo redirected away from the requested page. $CHECK_SESSION")
                return true
            }

            override fun onReceivedHttpError(
                view: WebView, request: WebResourceRequest, response: WebResourceResponse
            ) {
                if (!request.isForMainFrame) return
                val status = response.statusCode
                val message = if (status == 401 || status == 403) CHECK_SESSION else "Try again."
                finish(error = "Parfumo returned HTTP $status. $message")
            }

            override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
                if (request.isForMainFrame) finish(error = "Could not load Parfumo: ${error.description}")
            }

            override fun onPageFinished(view: WebView, loadedUrl: String) {
                if (completed || view.url != loadedUrl) return
                if (!isFragrancePage(Uri.parse(loadedUrl))) {
                    finish(error = "Parfumo did not load the requested page. $CHECK_SESSION")
                    return
                }

                view.evaluateJavascript("document.documentElement.outerHTML") { value ->
                    if (completed) return@evaluateJavascript
                    val body = if (view.url == loadedUrl) {
                        runCatching { JSONTokener(value).nextValue() as? String }.getOrNull()
                    } else null
                    if (body.isNullOrBlank()) finish(error = "Could not read the Parfumo page. Try again.")
                    else finish(body = body)
                }
            }
        }
        handler.postDelayed({ finish(error = "Parfumo took too long to load. Try again.") }, 15_000)
        browser.loadUrl(url.toString())
    }

    @Command
    fun clearSession(invoke: Invoke) = host.runOnUiThread {
        val manager = CookieManager.getInstance()
        val deletions = mutableSetOf<Pair<String, String>>()
        for (domain in listOf("www.parfumo.com", "parfumo.com")) {
            val origin = "https://$domain"
            WebStorage.getInstance().deleteOrigin(origin)
            for (cookie in manager.getCookie("$origin/").orEmpty().split(';')) {
                val name = cookie.substringBefore('=').trim()
                if (name.isEmpty()) continue
                val expired = "$name=; Path=/; Max-Age=0; Secure; HttpOnly"
                deletions.add(origin to expired)
                deletions.add(origin to "$expired; Domain=parfumo.com")
            }
        }
        var remaining = deletions.size
        if (remaining == 0) invoke.resolve()
        for ((origin, expired) in deletions) {
            manager.setCookie(origin, expired) {
                if (--remaining == 0) {
                    manager.flush()
                    invoke.resolve()
                }
            }
        }
    }
}
