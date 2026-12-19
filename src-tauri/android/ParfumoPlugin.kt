package com.scentkeep.app

import android.app.Activity
import android.app.Dialog
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.webkit.CookieManager
import android.webkit.WebResourceRequest
import android.webkit.WebStorage
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.LinearLayout
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

private const val PARFUMO = "https://www.parfumo.com/"

@TauriPlugin
class ParfumoPlugin(private val host: Activity) : Plugin(host) {
    @Command
    fun openLogin(invoke: Invoke) = host.runOnUiThread {
        val dialog = Dialog(host, android.R.style.Theme_Material_Light_NoActionBar)
        val content = LinearLayout(host).apply { orientation = LinearLayout.VERTICAL }
        val browser = WebView(host).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.allowFileAccess = false
            settings.allowContentAccess = false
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
