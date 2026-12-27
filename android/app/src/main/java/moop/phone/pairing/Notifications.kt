package moop.phone.pairing

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import moop.phone.R
import moop.phone.server.PendingBrowser
import moop.phone.ui.MainActivity

/** The "Moop is on" notification, and an alert when a browser asks to connect. */
class Notifications(private val context: Context) {
    private val manager = context.getSystemService(NotificationManager::class.java)
    private var announced = emptySet<String>()

    init {
        manager.createNotificationChannel(
            NotificationChannel(RUNNING, context.getString(R.string.channel_running), NotificationManager.IMPORTANCE_LOW),
        )
        manager.createNotificationChannel(
            NotificationChannel(REQUESTS, context.getString(R.string.channel_requests), NotificationManager.IMPORTANCE_HIGH),
        )
    }

    fun running(): Notification = builder(RUNNING).setContentTitle(context.getString(R.string.running)).setOngoing(true).build()

    /**
     * Announces new requests. Approval happens only in the app, where the code is shown next to
     * the button, so nobody approves a browser without comparing codes.
     */
    fun showPending(pending: List<PendingBrowser>) {
        val ids = pending.map { it.id }.toSet()
        if (ids.isEmpty()) {
            manager.cancel(REQUEST_ID)
        } else if (!announced.containsAll(ids)) {
            val newest = pending.last()
            manager.notify(
                REQUEST_ID,
                builder(REQUESTS)
                    .setContentTitle(context.getString(R.string.wants_to_connect, newest.label))
                    .setContentText(context.getString(R.string.tap_to_compare))
                    .setAutoCancel(true)
                    .build(),
            )
        }
        announced = ids
    }

    private fun builder(channel: String) = Notification.Builder(context, channel)
        .setSmallIcon(R.drawable.ic_mark)
        .setColor(context.getColor(R.color.accent))
        .setContentIntent(
            PendingIntent.getActivity(context, 0, Intent(context, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE),
        )

    companion object {
        const val RUNNING_ID = 1
        private const val REQUEST_ID = 2
        private const val RUNNING = "running"
        private const val REQUESTS = "requests"
    }
}
