package io.github.studentofknowledge1.talib

import android.app.Activity
import android.app.DownloadManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.StatFs
import android.print.PrintAttributes
import android.print.PrintManager
import android.provider.OpenableColumns
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import kotlin.concurrent.thread

@InvokeArg
class NameArgs {
  lateinit var name: String
}

@InvokeArg
class OpenArgs {
  lateinit var url: String
}

@InvokeArg
class SaveArgs {
  lateinit var name: String
  lateinit var text: String
}

@InvokeArg
class StartArgs {
  lateinit var url: String
  lateinit var name: String
  var metered: Boolean = false
}

@InvokeArg
class AwakeArgs {
  var on: Boolean = false
}

/**
 * What the app asks of Android (app/src-tauri/src/android.rs).
 *
 * The data's archive is fetched by the system's own download service: it goes on when the app is left or the screen is off,
 * goes on after a cut from where it was, and waits for a network of the kind allowed. It is written under another name until it
 * is whole, so that the archive is there or is not.
 */
@TauriPlugin
class Phone(private val activity: Activity) : Plugin(activity) {
  private val downloads = activity.getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
  private val kept = activity.getSharedPreferences("fetch", Context.MODE_PRIVATE)

  /** A file the person chose, while it is copied. */
  @Volatile private var copying: Thread? = null
  @Volatile private var copyFailed: String? = null

  /** The folder the download service may write in: the app's own, in the phone's shared storage. */
  private fun folder(): File = activity.getExternalFilesDir(null) ?: activity.filesDir
  private fun whole(name: String) = File(folder(), name)
  private fun part(name: String) = File(folder(), "$name.part")

  @Command
  fun place(invoke: Invoke) {
    val args = invoke.parseArgs(NameArgs::class.java)
    invoke.resolve(JSObject().put("path", whole(args.name).path))
  }

  @Command
  fun fetch(invoke: Invoke) {
    val name = invoke.parseArgs(NameArgs::class.java).name
    val answer = standing(name)
    answer.put("free", StatFs(activity.filesDir.path).availableBytes)
    invoke.resolve(answer)
  }

  private fun told(state: String, done: Long, why: String? = null): JSObject =
    JSObject().put("state", state).put("done", done).put("why", why)

  private fun standing(name: String): JSObject {
    if (whole(name).exists()) return told("here", whole(name).length())
    if (copying != null) return told("running", part(name).length())
    copyFailed?.let { return told("failed", 0, it) }
    val id = kept.getLong(DOWNLOAD, NONE)
    if (id == NONE) return told("none", 0)
    downloads.query(DownloadManager.Query().setFilterById(id)).use { row ->
      if (!row.moveToFirst()) {
        // taken off the list of downloads by hand
        kept.edit().remove(DOWNLOAD).apply()
        return told("none", 0)
      }
      val done = row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR))
      val reason = row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_REASON))
      return when (row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS))) {
        DownloadManager.STATUS_SUCCESSFUL -> {
          if (!part(name).renameTo(whole(name))) return told("failed", 0, "gone")
          kept.edit().remove(DOWNLOAD).apply()
          downloads.remove(id)
          told("here", done)
        }
        DownloadManager.STATUS_FAILED -> told(
          "failed", 0, if (reason == DownloadManager.ERROR_INSUFFICIENT_SPACE) "room" else "error $reason"
        )
        DownloadManager.STATUS_PAUSED -> told(
          "waiting", done, if (reason == DownloadManager.PAUSED_QUEUED_FOR_WIFI) "wifi" else "network"
        )
        DownloadManager.STATUS_PENDING -> told("waiting", done)
        else -> told("running", done)
      }
    }
  }

  @Command
  fun start(invoke: Invoke) {
    val args = invoke.parseArgs(StartArgs::class.java)
    forget(args.name)
    val request = DownloadManager.Request(Uri.parse(args.url))
      .setTitle(activity.getString(R.string.app_name))
      .setDescription(activity.getString(R.string.fetching))
      .setAllowedOverMetered(args.metered)
      .setAllowedOverRoaming(false)
      .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE)
      .setDestinationInExternalFilesDir(activity, null, part(args.name).name)
    kept.edit().putLong(DOWNLOAD, downloads.enqueue(request)).apply()
    invoke.resolve()
  }

  @Command
  fun stop(invoke: Invoke) {
    forget(invoke.parseArgs(NameArgs::class.java).name)
    invoke.resolve()
  }

  /** What was fetched so far goes, and the download with it. */
  private fun forget(name: String) {
    val id = kept.getLong(DOWNLOAD, NONE)
    if (id != NONE) downloads.remove(id)
    kept.edit().remove(DOWNLOAD).apply()
    copyFailed = null
    part(name).delete()
  }

  @Command
  fun choose(invoke: Invoke) {
    val ask = Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*")
    startActivityForResult(invoke, ask, "chosen")
  }

  @ActivityCallback
  fun chosen(invoke: Invoke, result: ActivityResult) {
    val from = result.data?.data
    if (result.resultCode == Activity.RESULT_OK && from != null) {
      val name = invoke.parseArgs(NameArgs::class.java).name
      forget(name)
      copying = thread {
        try {
          activity.contentResolver.openInputStream(from)!!.use { read ->
            part(name).outputStream().use { read.copyTo(it, 1 shl 20) }
          }
          if (!part(name).renameTo(whole(name))) copyFailed = "gone"
        } catch (e: Exception) {
          part(name).delete()
          copyFailed = e.message ?: e.toString()
        }
        copying = null
      }
    }
    invoke.resolve()
  }

  @Command
  fun open(invoke: Invoke) {
    val url = Uri.parse(invoke.parseArgs(OpenArgs::class.java).url)
    val mail = url.scheme == "mailto"
    try {
      activity.startActivity(Intent(if (mail) Intent.ACTION_SENDTO else Intent.ACTION_VIEW, url))
      invoke.resolve()
    } catch (e: ActivityNotFoundException) {
      invoke.reject(e.message)
    }
  }

  @Command
  fun save(invoke: Invoke) {
    val args = invoke.parseArgs(SaveArgs::class.java)
    val ask = Intent(Intent.ACTION_CREATE_DOCUMENT)
      .addCategory(Intent.CATEGORY_OPENABLE)
      .setType("application/json")
      .putExtra(Intent.EXTRA_TITLE, args.name)
    startActivityForResult(invoke, ask, "saved")
  }

  @ActivityCallback
  fun saved(invoke: Invoke, result: ActivityResult) {
    val to = result.data?.data
    if (result.resultCode != Activity.RESULT_OK || to == null) {
      invoke.resolve(JSObject().put("name", null))
      return
    }
    try {
      val text = invoke.parseArgs(SaveArgs::class.java).text
      activity.contentResolver.openOutputStream(to, "wt")!!.use { it.write(text.toByteArray()) }
      invoke.resolve(JSObject().put("name", nameOf(to)))
    } catch (e: Exception) {
      invoke.reject(e.message ?: e.toString())
    }
  }

  private fun nameOf(file: Uri): String =
    activity.contentResolver.query(file, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
      if (it.moveToFirst()) it.getString(0) else null
    } ?: file.lastPathSegment ?: file.toString()

  /** The screen stays on while the content is made ready: an app that is not seen is put to sleep. */
  @Command
  fun awake(invoke: Invoke) {
    val on = invoke.parseArgs(AwakeArgs::class.java).on
    activity.runOnUiThread {
      if (on) activity.window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
      else activity.window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    }
    invoke.resolve()
  }

  private var page: WebView? = null

  override fun load(webView: WebView) {
    page = webView
  }

  /** The page, as it is styled for paper, to the system's print service. */
  @Command
  fun print(invoke: Invoke) {
    val name = activity.getString(R.string.app_name)
    activity.runOnUiThread {
      val service = activity.getSystemService(Context.PRINT_SERVICE) as? PrintManager
      val shown = page
      if (service == null || shown == null) {
        invoke.reject("no print service")
      } else {
        service.print(name, shown.createPrintDocumentAdapter(name), PrintAttributes.Builder().build())
        invoke.resolve()
      }
    }
  }

  private companion object {
    const val DOWNLOAD = "download"
    const val NONE = -1L
  }
}
