package moop.phone.media

import android.graphics.Bitmap
import android.media.ThumbnailUtils
import android.util.Size
import android.webkit.MimeTypeMap
import java.io.File
import java.io.IOException
import java.util.concurrent.Executors

/** Draws small pictures of the phone's photos, videos and music for the desktop. */
class Thumbnails {
    // Decoding is memory-hungry, so only a few run at once.
    private val workers = Executors.newFixedThreadPool(3)

    /** Calls [onDone], from another thread, with whether [output] was written. */
    fun draw(source: File, output: File, size: Int, onDone: (Boolean) -> Unit) {
        workers.execute {
            val drawn = try {
                val picture = decode(source, Size(size, size))
                picture != null && output.outputStream().use { picture.compress(Bitmap.CompressFormat.JPEG, 82, it) }
            } catch (_: IOException) {
                false
            } catch (_: RuntimeException) {
                // Android's decoders throw all kinds of these for damaged files.
                false
            } catch (_: OutOfMemoryError) {
                false
            }
            onDone(drawn)
        }
    }

    fun stop() {
        workers.shutdownNow()
    }

    private fun decode(source: File, size: Size): Bitmap? {
        val type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(source.extension.lowercase())
        return when (type?.substringBefore('/')) {
            "image" -> ThumbnailUtils.createImageThumbnail(source, size, null)
            "video" -> ThumbnailUtils.createVideoThumbnail(source, size, null)
            "audio" -> ThumbnailUtils.createAudioThumbnail(source, size, null)
            else -> null
        }
    }
}
