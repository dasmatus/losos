package us.dasmat.losos.companion

import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.os.Build
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.DocumentsContract.Root
import android.provider.DocumentsProvider
import android.webkit.MimeTypeMap
import java.io.File
import java.io.FileNotFoundException

/**
 * The synced folder in Android's Files and in every app that opens or saves
 * documents, to read and to write. What is written here `losos sync` sends
 * to the box; a document's id is its path in the folder.
 */
class LososFiles : DocumentsProvider() {
  private val folder: File
    get() = File(requireNotNull(context).applicationInfo.dataDir, "LosOS")

  override fun onCreate() = true

  override fun queryRoots(projection: Array<String>?): Cursor {
    val rows = MatrixCursor(projection ?: ROOTS)
    if (!folder.isDirectory) return rows
    rows
      .newRow()
      .add(Root.COLUMN_ROOT_ID, ROOT)
      .add(Root.COLUMN_DOCUMENT_ID, TOP)
      .add(Root.COLUMN_TITLE, "LosOS")
      .add(Root.COLUMN_ICON, requireNotNull(context).applicationInfo.icon)
      .add(Root.COLUMN_AVAILABLE_BYTES, folder.usableSpace)
      .add(Root.COLUMN_FLAGS, Root.FLAG_SUPPORTS_CREATE or Root.FLAG_LOCAL_ONLY or Root.FLAG_SUPPORTS_IS_CHILD)
    return rows
  }

  override fun queryDocument(id: String, projection: Array<String>?): Cursor =
    MatrixCursor(projection ?: DOCUMENTS).also { row(it, at(id)) }

  override fun queryChildDocuments(parent: String, projection: Array<String>?, order: String?): Cursor {
    val rows = MatrixCursor(projection ?: DOCUMENTS)
    at(parent).listFiles().orEmpty().filterNot(::ours).forEach { row(rows, it) }
    val resolver = requireNotNull(context).contentResolver
    rows.setNotificationUri(resolver, DocumentsContract.buildChildDocumentsUri(authority(requireNotNull(context)), parent))
    return rows
  }

  override fun openDocument(id: String, mode: String, signal: CancellationSignal?): ParcelFileDescriptor =
    ParcelFileDescriptor.open(at(id), ParcelFileDescriptor.parseMode(mode))

  override fun createDocument(parent: String, mime: String, name: String): String {
    val file = free(at(parent), name)
    val made = if (mime == Document.MIME_TYPE_DIR) file.mkdir() else file.createNewFile()
    if (!made) throw FileNotFoundException(name)
    return changed(file)
  }

  override fun deleteDocument(id: String) {
    val file = at(id)
    if (id == TOP || !file.deleteRecursively()) throw FileNotFoundException(id)
    revokeDocumentPermission(id)
    changed(file)
  }

  override fun renameDocument(id: String, name: String): String {
    val file = at(id)
    return moved(file, free(requireNotNull(file.parentFile), name))
  }

  override fun moveDocument(id: String, from: String, to: String): String {
    val file = at(id)
    return moved(file, free(at(to), file.name))
  }

  override fun isChildDocument(parent: String, id: String) =
    parent == TOP || id == parent || id.startsWith("$parent/")

  private fun moved(from: File, to: File): String {
    if (!from.renameTo(to)) throw FileNotFoundException(from.name)
    changed(from)
    return changed(to)
  }

  /** The file behind `id`, which never leads out of the folder. */
  private fun at(id: String): File {
    if (id == TOP) return folder
    val file = File(folder, id)
    val inside = file.canonicalPath.startsWith(folder.canonicalPath + File.separator)
    if (!inside || !file.exists()) throw FileNotFoundException(id)
    return file
  }

  private fun id(file: File): String = file.relativeTo(folder).path.ifEmpty { TOP }

  /** `name` in `parent`, numbered when it is taken. */
  private fun free(parent: File, name: String): File {
    val plain = name.replace('/', '_').trim('.').ifEmpty { "_" }
    val stem = plain.substringBeforeLast('.')
    val end = if ('.' in plain) "." + plain.substringAfterLast('.') else ""
    return generateSequence(0) { it + 1 }
      .map { File(parent, if (it == 0) plain else "$stem ($it)$end") }
      .first { !it.exists() }
  }

  /** Tell whoever lists its folder, and answer its id. */
  private fun changed(file: File): String {
    val own = requireNotNull(context)
    val parent = id(file.parentFile ?: folder)
    own.contentResolver.notifyChange(DocumentsContract.buildChildDocumentsUri(authority(own), parent), null)
    return id(file)
  }

  private fun row(rows: MatrixCursor, file: File) {
    val edit = Document.FLAG_SUPPORTS_DELETE or Document.FLAG_SUPPORTS_RENAME or moves()
    val flags =
      when {
        file == folder -> Document.FLAG_DIR_SUPPORTS_CREATE
        file.isDirectory -> edit or Document.FLAG_DIR_SUPPORTS_CREATE
        else -> edit or Document.FLAG_SUPPORTS_WRITE
      }
    rows
      .newRow()
      .add(Document.COLUMN_DOCUMENT_ID, id(file))
      .add(Document.COLUMN_DISPLAY_NAME, file.name)
      .add(Document.COLUMN_MIME_TYPE, mime(file))
      .add(Document.COLUMN_SIZE, file.length())
      .add(Document.COLUMN_LAST_MODIFIED, file.lastModified())
      .add(Document.COLUMN_FLAGS, flags)
  }

  private fun moves() = if (Build.VERSION.SDK_INT >= 24) Document.FLAG_SUPPORTS_MOVE else 0

  private fun mime(file: File): String =
    if (file.isDirectory) Document.MIME_TYPE_DIR
    else MimeTypeMap.getSingleton().getMimeTypeFromExtension(file.extension.lowercase()) ?: "application/octet-stream"

  companion object {
    const val ROOT = "losos"
    private const val TOP = "/"
    private val ROOTS =
      arrayOf(Root.COLUMN_ROOT_ID, Root.COLUMN_DOCUMENT_ID, Root.COLUMN_TITLE, Root.COLUMN_ICON, Root.COLUMN_FLAGS, Root.COLUMN_AVAILABLE_BYTES)
    private val DOCUMENTS =
      arrayOf(
        Document.COLUMN_DOCUMENT_ID,
        Document.COLUMN_DISPLAY_NAME,
        Document.COLUMN_MIME_TYPE,
        Document.COLUMN_SIZE,
        Document.COLUMN_LAST_MODIFIED,
        Document.COLUMN_FLAGS,
      )

    fun authority(context: Context) = "${context.packageName}.files"

    /** What a sync in progress leaves for a moment. */
    private fun ours(file: File) = file.name.startsWith(".losos-part-")
  }
}
