package moop.phone.device

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.net.TrafficStats
import android.os.BatteryManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import kotlin.math.abs
import kotlin.math.roundToInt
import org.json.JSONObject

/**
 * Reports what only Android knows: the battery, network totals and the phone itself. Mirrors
 * `DeviceStatus` in server/crates/core/src/monitor.rs.
 */
class DeviceWatch(private val context: Context, private val onStatus: (JSONObject) -> Unit) {
    private val handler = Handler(Looper.getMainLooper())
    private val batteryManager = context.getSystemService(BatteryManager::class.java)
    private val designMah = readDesignCapacity()
    private var battery: Intent? = null

    private val receiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            battery = intent
            report()
        }
    }

    private val everySecond = object : Runnable {
        override fun run() {
            report()
            handler.postDelayed(this, 1000)
        }
    }

    /** Android sends the battery's state at once, and again whenever it changes. */
    fun start() {
        context.registerReceiver(receiver, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
    }

    fun stop() {
        handler.removeCallbacks(everySecond)
        context.unregisterReceiver(receiver)
    }

    /** Reports every second while someone has the system monitor open. */
    fun setWatched(watched: Boolean) {
        handler.removeCallbacks(everySecond)
        if (watched) handler.post(everySecond)
    }

    private fun report() {
        val battery = battery ?: return
        onStatus(
            JSONObject()
                .put("model", Build.MODEL)
                .put("android", Build.VERSION.RELEASE)
                .put("chip", if (Build.VERSION.SDK_INT >= 31) Build.SOC_MODEL else Build.HARDWARE)
                .put("uptime_seconds", SystemClock.elapsedRealtime() / 1000)
                .put("received", TrafficStats.getTotalRxBytes().coerceAtLeast(0))
                .put("sent", TrafficStats.getTotalTxBytes().coerceAtLeast(0))
                .put("battery", describe(battery)),
        )
    }

    private fun describe(battery: Intent): JSONObject {
        val status = battery.getIntExtra(BatteryManager.EXTRA_STATUS, 0)
        val scale = battery.getIntExtra(BatteryManager.EXTRA_SCALE, 100).coerceAtLeast(1)
        val charge = batteryManager.getIntProperty(BatteryManager.BATTERY_PROPERTY_CHARGE_COUNTER)
        val toFull = batteryManager.computeChargeTimeRemaining()
        return JSONObject()
            .put("percent", battery.getIntExtra(BatteryManager.EXTRA_LEVEL, 0) * 100 / scale)
            .put("charging", status == BatteryManager.BATTERY_STATUS_CHARGING)
            .put("status", STATUS[status] ?: "Unknown")
            .put("source", SOURCE[battery.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0)])
            .put("health", HEALTH[battery.getIntExtra(BatteryManager.EXTRA_HEALTH, 0)] ?: "Unknown")
            .put("technology", battery.getStringExtra(BatteryManager.EXTRA_TECHNOLOGY).orEmpty())
            .put("celsius", battery.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) / 10.0)
            .put("volts", battery.getIntExtra(BatteryManager.EXTRA_VOLTAGE, 0) / 1000.0)
            .put("milliamps", currentMilliamps())
            .put("charge_mah", if (charge > 0) charge / 1000 else null)
            .put("design_mah", designMah)
            .put("minutes_to_full", if (toFull > 0) toFull / 60_000 else null)
    }

    private fun currentMilliamps(): Int {
        // Phones disagree on the sign, so the status decides the direction instead.
        val current = batteryManager.getIntProperty(BatteryManager.BATTERY_PROPERTY_CURRENT_NOW)
        return if (current == Int.MIN_VALUE) 0 else (abs(current) / 1000.0).roundToInt()
    }

    /** There is no public way to ask for the capacity the battery had when new. */
    private fun readDesignCapacity(): Int? = try {
        val profile = Class.forName("com.android.internal.os.PowerProfile")
        val instance = profile.getConstructor(Context::class.java).newInstance(context)
        (profile.getMethod("getBatteryCapacity").invoke(instance) as Double).roundToInt().takeIf { it > 0 }
    } catch (_: ReflectiveOperationException) {
        null
    }

    private companion object {
        val STATUS = mapOf(
            BatteryManager.BATTERY_STATUS_CHARGING to "Charging",
            BatteryManager.BATTERY_STATUS_DISCHARGING to "On battery",
            BatteryManager.BATTERY_STATUS_FULL to "Full",
            BatteryManager.BATTERY_STATUS_NOT_CHARGING to "Plugged in, not charging",
        )
        val SOURCE = mapOf(
            BatteryManager.BATTERY_PLUGGED_AC to "Charger",
            BatteryManager.BATTERY_PLUGGED_USB to "USB",
            BatteryManager.BATTERY_PLUGGED_WIRELESS to "Wireless",
        )
        val HEALTH = mapOf(
            BatteryManager.BATTERY_HEALTH_GOOD to "Good",
            BatteryManager.BATTERY_HEALTH_OVERHEAT to "Overheating",
            BatteryManager.BATTERY_HEALTH_DEAD to "Worn out",
            BatteryManager.BATTERY_HEALTH_OVER_VOLTAGE to "Voltage too high",
            BatteryManager.BATTERY_HEALTH_COLD to "Too cold",
            BatteryManager.BATTERY_HEALTH_UNSPECIFIED_FAILURE to "Faulty",
        )
    }
}
