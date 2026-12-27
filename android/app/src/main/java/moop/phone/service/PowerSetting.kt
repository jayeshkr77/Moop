package moop.phone.service

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** Whether the person turned Moop on. Remembered, because an update or Android itself may stop the service. */
class PowerSetting(context: Context) {
    private val store = context.getSharedPreferences("moop", Context.MODE_PRIVATE)

    var on: Boolean
        get() = store.getBoolean("on", false)
        set(value) = store.edit().putBoolean("on", value).apply()
}

/** Turns Moop back on after an update. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_MY_PACKAGE_REPLACED && PowerSetting(context).on) MoopService.start(context)
    }
}
