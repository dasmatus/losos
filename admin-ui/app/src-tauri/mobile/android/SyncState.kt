package us.dasmat.losos.companion

import android.content.Context
import java.io.File
import org.json.JSONObject

/**
 * How syncing is doing with every box it is on for, read from the records
 * losos::sync keeps: `wanted` and `paused` are marks, `status.json` the rest.
 */
class SyncState(context: Context) {
  private val records =
    File(context.applicationInfo.dataDir, "sync").listFiles().orEmpty().filter { File(it, "wanted").exists() }

  private val states =
    records.map { record ->
      if (isPaused(record)) JSONObject().put("stage", "paused")
      else runCatching { JSONObject(File(record, "status.json").readText()) }.getOrDefault(JSONObject())
    }

  /** Whether syncing is on for a box at all. */
  val wanted: Boolean
    get() = records.isNotEmpty()

  /** Paused with every box. */
  val paused: Boolean
    get() = records.isNotEmpty() && records.all(::isPaused)

  private fun isPaused(record: File) = File(record, "paused").exists()

  fun pause(on: Boolean) =
    records.forEach { record ->
      val mark = File(record, "paused")
      if (on) mark.createNewFile() else mark.delete()
    }

  /** The state in a line; what needs the person goes first. */
  fun line(context: Context): String {
    val worst =
      listOf("failed", "syncing", "off", "synced", "paused")
        .firstNotNullOfOrNull { stage -> states.find { it.optString("stage", "off") == stage } } ?: JSONObject()
    val total = worst.optInt("total")
    return when (worst.optString("stage", "off")) {
      "failed" -> context.getString(R.string.sync_failed)
      "synced" -> context.getString(R.string.sync_synced)
      "paused" -> context.getString(R.string.sync_paused)
      else ->
        if (total == 0) context.getString(R.string.sync_looking)
        else context.getString(R.string.sync_working, worst.optInt("done"), total)
    }
  }

  /** What stopped it, where something did. */
  fun trouble(): String? =
    states.firstOrNull { it.optString("stage") == "failed" }?.optString("detail")?.takeIf(String::isNotBlank)
}
