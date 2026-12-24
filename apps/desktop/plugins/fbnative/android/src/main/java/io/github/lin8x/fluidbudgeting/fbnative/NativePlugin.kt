package io.github.lin8x.fluidbudgeting.fbnative

import android.app.Activity
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.view.WindowManager
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.security.KeyStore
import java.security.MessageDigest
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

@InvokeArg class PathArgs { lateinit var path: String }
@InvokeArg class ValueArgs { lateinit var value: String }
@InvokeArg class SecureArgs { var on: Boolean = true }

/** App icon choices and their launcher entries (activity aliases added by scripts/android-icons.sh).
 *  The default one keeps the name MainActivity, so shortcuts from older versions still work. */
private val ICONS = mapOf(
    "default" to "MainActivity", "dark" to "IconDark", "ocean" to "IconOcean", "minimal" to "IconMinimal",
    "mint" to "IconMint", "sunset" to "IconSunset", "grape" to "IconGrape", "rose" to "IconRose",
)

@TauriPlugin
class NativePlugin(private val activity: Activity) : Plugin(activity) {
    private val alias = "fluidbudgeting-unlock"
    private val prefs by lazy { activity.getSharedPreferences("fbnative", Context.MODE_PRIVATE) }

    override fun load(webView: android.webkit.WebView) {
        // Block screenshots, screen recording and the recent-apps thumbnail by default.
        activity.runOnUiThread { activity.window.setFlags(WindowManager.LayoutParams.FLAG_SECURE, WindowManager.LayoutParams.FLAG_SECURE) }
    }

    @Command
    fun setSecure(invoke: Invoke) {
        val on = invoke.parseArgs(SecureArgs::class.java).on
        activity.runOnUiThread {
            if (on) activity.window.setFlags(WindowManager.LayoutParams.FLAG_SECURE, WindowManager.LayoutParams.FLAG_SECURE)
            else activity.window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
        invoke.resolve(JSObject())
    }

    /** Show one launcher entry and hide the others. The new one comes first, so there is always one. */
    @Command
    fun setAppIcon(invoke: Invoke) {
        val chosen = ICONS[invoke.parseArgs(ValueArgs::class.java).value]
        if (chosen == null) { invoke.reject("unknown icon"); return }
        val pm = activity.packageManager
        fun show(entry: String, on: Boolean) = pm.setComponentEnabledSetting(
            ComponentName(activity.packageName, "io.github.lin8x.fluidbudgeting.$entry"),
            if (on) PackageManager.COMPONENT_ENABLED_STATE_ENABLED else PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
            PackageManager.DONT_KILL_APP,
        )
        try {
            show(chosen, true)
            ICONS.values.filter { it != chosen }.forEach { show(it, false) }
            invoke.resolve(JSObject())
        } catch (e: Exception) { invoke.reject(e.message ?: "The icon could not be changed") }
    }

    /** Which store installed us: decides how updates are applied. */
    @Command
    fun installSource(invoke: Invoke) {
        val pm = activity.packageManager
        val installer = try {
            if (Build.VERSION.SDK_INT >= 30) pm.getInstallSourceInfo(activity.packageName).installingPackageName
            else @Suppress("DEPRECATION") pm.getInstallerPackageName(activity.packageName)
        } catch (e: Exception) { null }
        invoke.resolve(JSObject().put("installer", installer ?: ""))
    }

    /** Hand a verified APK to the system installer. */
    @Command
    fun installApk(invoke: Invoke) {
        val path = invoke.parseArgs(PathArgs::class.java).path
        if (Build.VERSION.SDK_INT >= 26 && !activity.packageManager.canRequestPackageInstalls()) {
            activity.startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + activity.packageName)))
            invoke.reject("Allow FluidBudgeting to install updates, then tap Update now again.")
            return
        }
        val uri = FileProvider.getUriForFile(activity, activity.packageName + ".fbupdates", File(path))
        val intent = Intent(Intent.ACTION_VIEW).setDataAndType(uri, "application/vnd.android.package-archive")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        activity.startActivity(intent)
        invoke.resolve(JSObject())
    }

    /** SHA-256 of our own signing certificate, compared with the official fingerprint. */
    @Command
    fun appCertSha256(invoke: Invoke) {
        val pm = activity.packageManager
        val sigs = if (Build.VERSION.SDK_INT >= 28) {
            pm.getPackageInfo(activity.packageName, PackageManager.GET_SIGNING_CERTIFICATES).signingInfo?.apkContentsSigners
        } else @Suppress("DEPRECATION") pm.getPackageInfo(activity.packageName, PackageManager.GET_SIGNATURES).signatures
        val cert = sigs?.firstOrNull()?.toByteArray()
        val hex = cert?.let { MessageDigest.getInstance("SHA-256").digest(it).joinToString(":") { b -> "%02X".format(b) } } ?: ""
        invoke.resolve(JSObject().put("value", hex))
    }

    private fun key(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getEntry(alias, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256).build())
        return gen.generateKey()
    }

    /** Keep the unlock token encrypted with a hardware-backed key. The app asks for
     *  a fingerprint or face (BiometricPrompt) before reading it. */
    @Command
    fun keystorePut(invoke: Invoke) {
        val v = invoke.parseArgs(ValueArgs::class.java).value
        val c = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.ENCRYPT_MODE, key()) }
        val blob = c.iv + c.doFinal(v.toByteArray())
        prefs.edit().putString("token", Base64.encodeToString(blob, Base64.NO_WRAP)).apply()
        invoke.resolve(JSObject())
    }

    @Command
    fun keystoreGet(invoke: Invoke) {
        val blob = prefs.getString("token", null)?.let { Base64.decode(it, Base64.NO_WRAP) }
        if (blob == null) { invoke.reject("Biometric unlock isn't set up"); return }
        val c = Cipher.getInstance("AES/GCM/NoPadding").apply { init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, blob.copyOfRange(0, 12))) }
        invoke.resolve(JSObject().put("value", String(c.doFinal(blob.copyOfRange(12, blob.size)))))
    }

    @Command
    fun keystoreClear(invoke: Invoke) {
        prefs.edit().remove("token").apply()
        invoke.resolve(JSObject())
    }
}
