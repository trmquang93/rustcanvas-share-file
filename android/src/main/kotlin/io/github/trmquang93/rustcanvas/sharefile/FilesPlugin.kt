package io.github.trmquang93.rustcanvas.sharefile

import android.content.ClipData
import android.content.Intent
import androidx.core.content.FileProvider
import io.github.trmquang93.rustcanvas.plugin.RustCanvasCall
import io.github.trmquang93.rustcanvas.plugin.RustCanvasEnv
import io.github.trmquang93.rustcanvas.plugin.RustCanvasPlugin
import java.io.File

/**
 * Kotlin half of the `files` plugin: `share {path, mime, name}` shows the system share sheet for a file Rust wrote under
 * the app's data folder. The file is copied to the cache under its display name, the only folder the provider exposes.
 * Replies `{}` once the sheet is up; fails when there is no file.
 */
class FilesPlugin : RustCanvasPlugin {
    override val ns = "files"
    private var env: RustCanvasEnv? = null

    override fun start(env: RustCanvasEnv) {
        this.env = env
    }

    override fun call(call: RustCanvasCall) {
        val env = env ?: return
        if (call.op != "share") return env.ctx.fail(call.token, "unknown op '${call.op}'")
        try {
            val source = File(call.args.optString("path"))
            if (!source.isFile) return env.ctx.fail(call.token, "no file to share")
            val activity = env.activity
            val dir = File(activity.cacheDir, "rustcanvas-share").apply { mkdirs() }
            val wanted = call.args.optString("name").replace('/', '-').trim()
            val copy = File(dir, if (wanted in listOf("", ".", "..")) source.name else wanted)
            source.copyTo(copy, overwrite = true)
            val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.rustcanvas.sharefile", copy)
            val send = Intent(Intent.ACTION_SEND)
                .setType(call.args.optString("mime").ifEmpty { "*/*" })
                .putExtra(Intent.EXTRA_STREAM, uri)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            send.clipData = ClipData.newRawUri(copy.name, uri) // lets the share sheet itself read the name
            val chooser = Intent.createChooser(send, null).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            activity.startActivity(chooser)
            env.ctx.reply(call.token)
        } catch (e: Exception) {
            env.ctx.fail(call.token, e.message ?: "could not share the file")
        }
    }
}
