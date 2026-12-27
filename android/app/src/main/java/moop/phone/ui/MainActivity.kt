package moop.phone.ui

import android.Manifest.permission.READ_EXTERNAL_STORAGE
import android.Manifest.permission.WRITE_EXTERNAL_STORAGE
import android.app.Activity
import android.app.AlertDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.text.format.DateUtils
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast
import moop.phone.R
import moop.phone.server.ApprovedBrowser
import moop.phone.server.MoopState
import moop.phone.server.PendingBrowser
import moop.phone.server.StateStore
import moop.phone.service.MoopService
import moop.phone.service.PowerSetting

/** The app's only screen: turn Moop on, see its address, decide which browsers may connect. */
class MainActivity : Activity() {
    private val render: (MoopState) -> Unit = ::show

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        find<Switch>(R.id.power).setOnClickListener {
            if ((it as Switch).isChecked) {
                MoopService.start(this)
                if (!storageAllowed()) askForStorage(TURNING_ON)
            } else {
                MoopService.stop(this)
            }
        }
        if (PowerSetting(this).on && !StateStore.state.running) MoopService.start(this)
        find<View>(R.id.address).setOnClickListener { copyAddress() }

        find<View>(R.id.allow_storage).setOnClickListener { askForStorage(ALLOW_PRESSED) }

        val opening = find<OpeningView>(R.id.opening)
        if (savedInstanceState == null) opening.play { opening.visibility = View.GONE } else opening.visibility = View.GONE
    }

    override fun onStart() {
        super.onStart()
        StateStore.observe(render)
    }

    override fun onResume() {
        super.onResume()
        find<View>(R.id.storage).visibleIf(!storageAllowed())
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, results: IntArray) {
        val refused = results.any { it != PERMISSION_GRANTED }
        // Android stops asking after two refusals, so only its settings page can help then.
        if (requestCode == ALLOW_PRESSED && refused && !shouldShowRequestPermissionRationale(WRITE_EXTERNAL_STORAGE)) {
            startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
        }
    }

    private fun storageAllowed() = checkSelfPermission(WRITE_EXTERNAL_STORAGE) == PERMISSION_GRANTED

    private fun askForStorage(reason: Int) =
        requestPermissions(arrayOf(READ_EXTERNAL_STORAGE, WRITE_EXTERNAL_STORAGE), reason)

    override fun onStop() {
        StateStore.remove(render)
        super.onStop()
    }

    private fun show(state: MoopState) {
        find<Switch>(R.id.power).isChecked = state.running

        val url = url(state)
        find<View>(R.id.connect).visibleIf(state.running)
        find<TextView>(R.id.address).text = url ?: getString(R.string.no_network)
        find<TextView>(R.id.address).isEnabled = url != null
        find<TextView>(R.id.address_hint).setText(if (url != null) R.string.address_hint else R.string.no_network_hint)

        find<TextView>(R.id.problem).run {
            text = state.problem?.let { getString(R.string.problem, it) }
            visibleIf(state.problem != null)
        }

        find<View>(R.id.pending_title).visibleIf(state.pending.isNotEmpty())
        fill(find(R.id.pending), R.layout.pending_browser, state.pending, ::bindPending)
        find<View>(R.id.approved_title).visibleIf(state.running)
        find<View>(R.id.none_approved).visibleIf(state.running && state.approved.isEmpty())
        fill(find(R.id.approved), R.layout.approved_browser, state.approved, ::bindApproved)
    }

    private fun bindPending(row: View, browser: PendingBrowser) {
        row.find<TextView>(R.id.label).text = browser.label
        row.find<TextView>(R.id.code).text = browser.code.chunked(3).joinToString(" ")
        row.find<View>(R.id.approve).setOnClickListener { MoopService.approve(this, browser.id) }
        row.find<View>(R.id.deny).setOnClickListener { MoopService.deny(this, browser.id) }
    }

    private fun bindApproved(row: View, browser: ApprovedBrowser) {
        row.find<TextView>(R.id.label).text = browser.label
        row.find<TextView>(R.id.since).text = getString(
            R.string.approved_since,
            DateUtils.formatDateTime(this, browser.approvedAtSeconds * 1000, DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_SHOW_TIME),
        )
        row.find<View>(R.id.revoke).setOnClickListener {
            AlertDialog.Builder(this)
                .setMessage(getString(R.string.revoke_question, browser.label))
                .setPositiveButton(R.string.revoke) { _, _ -> MoopService.revoke(this, browser.id) }
                .setNegativeButton(R.string.cancel, null)
                .show()
        }
    }

    private fun copyAddress() {
        val url = url(StateStore.state) ?: return
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Moop", url))
        Toast.makeText(this, R.string.copied, Toast.LENGTH_SHORT).show()
    }

    private fun url(state: MoopState): String? {
        val address = state.addresses.firstOrNull() ?: return null
        return state.port?.let { "https://$address:$it" }
    }

    private fun <T> fill(list: LinearLayout, layout: Int, items: List<T>, bind: (View, T) -> Unit) {
        list.removeAllViews()
        for (item in items) {
            val row = layoutInflater.inflate(layout, list as ViewGroup, false)
            bind(row, item)
            list.addView(row)
        }
    }

    private fun <V : View> find(id: Int): V = requireViewById(id)
    private fun <V : View> View.find(id: Int): V = requireViewById(id)

    private fun View.visibleIf(visible: Boolean) {
        visibility = if (visible) View.VISIBLE else View.GONE
    }

    private companion object {
        const val TURNING_ON = 1
        const val ALLOW_PRESSED = 2
    }
}
