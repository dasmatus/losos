package us.dasmat.losos.companion

import android.Manifest
import android.content.ActivityNotFoundException
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.provider.DocumentsContract
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.annotation.Keep
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

/** The app's window. src/sync/phone.rs calls the three methods by name. */
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // The page draws between the status bar and the keyboard or the
    // gesture bar, never under them.
    findViewById<View>(android.R.id.content).setBackgroundColor(getColor(R.color.losos_ground))
    ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { view, insets ->
      val types = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime()
      val taken = insets.getInsets(types)
      view.setPadding(taken.left, taken.top, taken.right, taken.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  @Keep
  fun startSyncing() = runOnUiThread {
    if (Build.VERSION.SDK_INT >= 33) {
      requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
    }
    SyncService.start(this)
  }

  @Keep
  fun stopSyncing() = runOnUiThread { stopService(Intent(this, SyncService::class.java)) }

  /** The synced folder in the system's Files. */
  @Keep
  fun showFiles() = runOnUiThread {
    // Files learns of the folder here, once there is one.
    contentResolver.notifyChange(DocumentsContract.buildRootsUri(LososFiles.authority(this)), null)
    val root = DocumentsContract.buildRootUri(LososFiles.authority(this), LososFiles.ROOT)
    val show = Intent(Intent.ACTION_VIEW).setDataAndType(root, DocumentsContract.Root.MIME_TYPE_ITEM)
    try {
      startActivity(show.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
    } catch (_: ActivityNotFoundException) {
      startActivity(Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*"))
    }
  }
}
