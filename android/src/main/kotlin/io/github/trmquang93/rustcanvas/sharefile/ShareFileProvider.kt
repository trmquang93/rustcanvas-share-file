package io.github.trmquang93.rustcanvas.sharefile

import androidx.core.content.FileProvider

/** Its own class, so an app's own `FileProvider` entry does not collide with this one when manifests merge. */
class ShareFileProvider : FileProvider()
