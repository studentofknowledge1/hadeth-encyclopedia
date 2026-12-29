package io.github.studentofknowledge1.talib

import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.addCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  /** The page keeps its own steps, and none of them is the web view's: see onCreate. */
  override val handleBackNavigation = false
  private var page: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)

    // the page is drawn between the system's bars and above the keyboard, not under them
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { view, insets ->
      val taken = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime()
      )
      view.setPadding(taken.left, taken.top, taken.right, taken.bottom)
      WindowInsetsCompat.CONSUMED
    }

    // Back is the page's first (app/ui/src/phone.ts): what is open over it closes, then a step back; else the app is left as
    // it is, behind the others
    onBackPressedDispatcher.addCallback(this) {
      val shown = page
      if (shown == null) {
        moveTaskToBack(true)
      } else {
        shown.evaluateJavascript("window.talibBack?.() === true") { took ->
          if (took != "true") moveTaskToBack(true)
        }
      }
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    page = webView
  }
}
