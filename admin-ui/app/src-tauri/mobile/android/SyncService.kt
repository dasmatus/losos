package us.dasmat.losos.companion

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper

/**
 * Keeps the app's process, whose Rust side syncs, running while another app
 * is in front, and says in its notification how that goes. The syncing
 * itself is losos::sync.
 */
class SyncService : Service() {
  private val clock = Handler(Looper.getMainLooper())
  private var shown: List<Any?> = emptyList()
  private val look =
    object : Runnable {
      override fun run() {
        refresh()
        clock.postDelayed(this, 2_000)
      }
    }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val state = SyncState(this)
    when (intent?.action) {
      "pause" -> state.pause(true)
      "resume" -> state.pause(false)
    }
    val now = SyncState(this)
    shown = parts(now)
    val said = notification(now)
    when {
      // Android 15 gives dataSync six hours a day, and this goes on all day.
      Build.VERSION.SDK_INT >= 34 -> startForeground(1, said, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
      Build.VERSION.SDK_INT >= 29 -> startForeground(1, said, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
      else -> startForeground(1, said)
    }
    clock.removeCallbacks(look)
    clock.postDelayed(look, 2_000)
    // Without the app there is nothing in the process to keep.
    return START_NOT_STICKY
  }

  override fun onDestroy() {
    clock.removeCallbacks(look)
    super.onDestroy()
  }

  private fun parts(state: SyncState) = listOf(state.line(this), state.trouble(), state.paused)

  /** Put a change into the notification; nothing to sync ends the service. */
  private fun refresh() {
    val state = SyncState(this)
    if (!state.wanted) return stopSelf()
    val now = parts(state)
    if (now == shown) return
    shown = now
    getSystemService(NotificationManager::class.java).notify(1, notification(state))
  }

  private fun notification(state: SyncState): Notification {
    val builder =
      if (Build.VERSION.SDK_INT >= 26) {
        val channel =
          NotificationChannel("sync", getString(R.string.sync_name), NotificationManager.IMPORTANCE_LOW)
        getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        Notification.Builder(this, "sync")
      } else {
        @Suppress("DEPRECATION") Notification.Builder(this)
      }
    val open = Intent(this, MainActivity::class.java)
    val said = listOfNotNull(state.line(this), state.trouble()).joinToString("\n")
    return builder
      .setSmallIcon(android.R.drawable.stat_notify_sync)
      .setContentTitle(getString(R.string.sync_name))
      .setContentText(state.line(this))
      .setStyle(Notification.BigTextStyle().bigText(said))
      .setContentIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE))
      .addAction(action(state.paused))
      .setOnlyAlertOnce(true)
      .setOngoing(true)
      .build()
  }

  private fun action(paused: Boolean): Notification.Action {
    val asked = Intent(this, SyncService::class.java).setAction(if (paused) "resume" else "pause")
    val press = PendingIntent.getService(this, 0, asked, PendingIntent.FLAG_IMMUTABLE)
    val words = getString(if (paused) R.string.sync_resume else R.string.sync_pause)
    return Notification.Action.Builder(null, words, press).build()
  }

  companion object {
    fun start(context: Context) {
      val service = Intent(context, SyncService::class.java)
      if (Build.VERSION.SDK_INT >= 26) {
        context.startForegroundService(service)
      } else {
        context.startService(service)
      }
    }
  }
}
