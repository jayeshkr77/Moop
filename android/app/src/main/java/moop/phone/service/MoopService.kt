package moop.phone.service

import android.app.Service
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.PowerManager
import android.provider.Settings
import java.io.File
import java.io.IOException
import moop.phone.device.DeviceWatch
import moop.phone.media.Thumbnails
import moop.phone.pairing.Notifications
import moop.phone.server.MoopState
import moop.phone.server.ServerCommand
import moop.phone.server.ServerMessage
import moop.phone.server.ServerProcess
import moop.phone.server.StateStore

/** Keeps the server running while Moop is on. */
class MoopService : Service() {
    private lateinit var notifications: Notifications
    private lateinit var addresses: LocalAddresses
    private lateinit var wakeLock: PowerManager.WakeLock
    private lateinit var wifiLock: WifiManager.WifiLock
    private val thumbnails = Thumbnails()
    private val deviceWatch by lazy { DeviceWatch(this) { server?.send(ServerCommand.Device(it)) } }
    private var server: ServerProcess? = null

    private val notifyPending: (MoopState) -> Unit = { notifications.showPending(it.pending) }

    override fun onCreate() {
        notifications = Notifications(this)
        startForeground(Notifications.RUNNING_ID, notifications.running())

        wakeLock = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "moop:server").apply { acquire() }
        wifiLock = applicationContext.getSystemService(WifiManager::class.java)
            .createWifiLock(WifiManager.WIFI_MODE_FULL_LOW_LATENCY, "moop:server").apply { acquire() }

        addresses = LocalAddresses(getSystemService(ConnectivityManager::class.java)) { current ->
            StateStore.update { it.copy(addresses = current) }
            server?.send(ServerCommand.Addresses(current))
        }
        startServer()
        addresses.start()
        deviceWatch.start()
        StateStore.observe(notifyPending)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> stopSelf()
            ACTION_COMMAND -> intent.command()?.let { server?.send(it) }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        StateStore.remove(notifyPending)
        notifications.showPending(emptyList())
        addresses.stop()
        server?.stop()
        thumbnails.stop()
        deviceWatch.stop()
        wifiLock.release()
        wakeLock.release()
        StateStore.update { MoopState(problem = it.problem) }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun startServer() {
        StateStore.update { MoopState(running = true) }
        val process = ServerProcess(::onMessage, ::fail)
        try {
            val libraries = File(applicationInfo.nativeLibraryDir)
            process.start(
                File(libraries, "libmoop.so"),
                listOf(
                    "--data", File(filesDir, "server").path,
                    // The tools are patched for this exact spelling, not the /data/user/0 one.
                    "--files", "/data/data/$packageName/files",
                    "--cache", cacheDir.path,
                    "--bootstrap", File(libraries, "libbootstrap.so").path,
                    "--name", Settings.Global.getString(contentResolver, Settings.Global.DEVICE_NAME) ?: Build.MODEL,
                ),
            )
            server = process
        } catch (e: IOException) {
            fail(e.message ?: "The server could not start")
        }
    }

    private fun onMessage(message: ServerMessage): Unit = when (message) {
        is ServerMessage.Ready -> StateStore.update { it.copy(port = message.port, problem = null) }
        is ServerMessage.Browsers -> StateStore.update { it.copy(pending = message.pending, approved = message.approved) }
        is ServerMessage.Thumbnail -> thumbnails.draw(File(message.source), File(message.output), message.size) {
            server?.send(ServerCommand.Thumbnail(message.id, it))
        }
        is ServerMessage.Watch -> {
            Handler(mainLooper).post { deviceWatch.setWatched(message.on) }
            Unit
        }
        is ServerMessage.Failure -> StateStore.update { it.copy(problem = message.message) }
    }

    private fun fail(details: String) {
        StateStore.update { it.copy(problem = details) }
        stopSelf()
    }

    companion object {
        private const val ACTION_STOP = "stop"
        private const val ACTION_COMMAND = "command"
        private const val EXTRA_KIND = "kind"
        private const val EXTRA_ID = "id"

        fun start(context: Context) {
            PowerSetting(context).on = true
            context.startForegroundService(Intent(context, MoopService::class.java))
        }

        fun stop(context: Context) {
            PowerSetting(context).on = false
            context.startService(ACTION_STOP) {}
        }

        fun approve(context: Context, id: String) = decide(context, "approve", id)
        fun deny(context: Context, id: String) = decide(context, "deny", id)
        fun revoke(context: Context, id: String) = decide(context, "revoke", id)

        private fun decide(context: Context, kind: String, id: String) = context.startService(ACTION_COMMAND) {
            putExtra(EXTRA_KIND, kind)
            putExtra(EXTRA_ID, id)
        }

        private fun Context.startService(action: String, fill: Intent.() -> Unit) {
            startService(Intent(this, MoopService::class.java).setAction(action).apply(fill))
        }

        private fun Intent.command(): ServerCommand? {
            val id = getStringExtra(EXTRA_ID) ?: return null
            return when (getStringExtra(EXTRA_KIND)) {
                "approve" -> ServerCommand.Approve(id)
                "deny" -> ServerCommand.Deny(id)
                "revoke" -> ServerCommand.Revoke(id)
                else -> null
            }
        }
    }
}
