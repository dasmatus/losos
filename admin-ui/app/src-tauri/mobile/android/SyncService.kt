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
import android.os.IBinder

/**
 * Keeps the app's process, whose Rust side syncs, running while another app
 * is in front. The syncing itself is losos::sync.
 */
class SyncService : Service() {
  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    if (Build.VERSION.SDK_INT >= 29) {
      startForeground(1, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
    } else {
      startForeground(1, notification())
    }
    // Without the app there is nothing in the process to keep.
    return START_NOT_STICKY
  }

  /** Android 15 gives a service like this six hours a day. */
  override fun onTimeout(startId: Int, fgsType: Int) = stopSelf()

  private fun notification(): Notification {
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
    return builder
      .setSmallIcon(android.R.drawable.stat_notify_sync)
      .setContentTitle(getString(R.string.sync_name))
      .setContentIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE))
      .setOngoing(true)
      .build()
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
