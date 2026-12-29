package io.github.studentofknowledge1.talib

import android.app.Activity
import android.app.DownloadManager
import android.content.Context
import android.net.Uri
import android.os.Environment
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class StartArgs {
  lateinit var url: String
  lateinit var file: String
  var metered: Boolean = false
}

/**
 * What the app asks of Android and neither Tauri nor its own plugins do (app/src-tauri/src/android.rs).
 *
 * The data's archive is fetched by the system's download service: it goes on when the app is left or the screen is off, goes on
 * after a cut from where it was, and waits for a network of the kind allowed. The app has one download at most.
 */
@TauriPlugin
class Phone(private val activity: Activity) : Plugin(activity) {
  private val downloads = activity.getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
  private lateinit var page: WebView

  override fun load(webView: WebView) {
    page = webView
  }

  @Command
  fun start(invoke: Invoke) {
    val args = invoke.parseArgs(StartArgs::class.java)
    downloads.enqueue(
      DownloadManager.Request(Uri.parse(args.url))
        .setTitle(activity.getString(R.string.app_name))
        .setDescription(activity.getString(R.string.fetching))
        .setAllowedOverMetered(args.metered)
        .setAllowedOverRoaming(false)
        .setDestinationInExternalFilesDir(activity, Environment.DIRECTORY_DOWNLOADS, args.file)
    )
    invoke.resolve()
  }

  @Command
  fun stop(invoke: Invoke) {
    downloads.query(DownloadManager.Query()).use { row ->
      while (row.moveToNext()) downloads.remove(row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_ID)))
    }
    invoke.resolve()
  }

  @Command
  fun standing(invoke: Invoke) {
    downloads.query(DownloadManager.Query()).use { row ->
      if (!row.moveToFirst()) return invoke.resolve(JSObject().put("state", "none").put("done", 0))
      fun of(column: String) = row.getLong(row.getColumnIndexOrThrow(column))
      val reason = of(DownloadManager.COLUMN_REASON).toInt()
      val (state, why) = when (of(DownloadManager.COLUMN_STATUS).toInt()) {
        DownloadManager.STATUS_SUCCESSFUL -> "here" to null
        DownloadManager.STATUS_FAILED ->
          "failed" to if (reason == DownloadManager.ERROR_INSUFFICIENT_SPACE) "room" else "error $reason"
        DownloadManager.STATUS_PAUSED ->
          "waiting" to if (reason == DownloadManager.PAUSED_QUEUED_FOR_WIFI) "wifi" else "network"
        DownloadManager.STATUS_PENDING -> "waiting" to null
        else -> "running" to null
      }
      invoke.resolve(
        JSObject().put("state", state).put("why", why).put("done", of(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR))
      )
    }
  }

  /** The page, as it is styled for paper, to the system's print service: the web view knows no `window.print`. */
  @Command
  fun print(invoke: Invoke) {
    val name = activity.getString(R.string.app_name)
    val service = activity.getSystemService(Context.PRINT_SERVICE) as? PrintManager ?: return invoke.reject("no print service")
    activity.runOnUiThread { service.print(name, page.createPrintDocumentAdapter(name), PrintAttributes.Builder().build()) }
    invoke.resolve()
  }

  /** Behind the other apps, as it is: what Back does at the first place, and Tauri would end the app. */
  @Command
  fun leave(invoke: Invoke) {
    activity.moveTaskToBack(true)
    invoke.resolve()
  }
}
