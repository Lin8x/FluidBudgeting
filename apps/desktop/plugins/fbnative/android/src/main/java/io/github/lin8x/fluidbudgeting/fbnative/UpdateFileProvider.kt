package io.github.lin8x.fluidbudgeting.fbnative

import androidx.core.content.FileProvider

// A distinct class so the manifest merger keeps this provider separate from the app's own FileProvider.
class UpdateFileProvider : FileProvider()
