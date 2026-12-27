package moop.phone.service

import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import java.net.Inet4Address
import java.net.NetworkInterface
import java.net.SocketException

/** Watches the phone's own addresses on Wi-Fi, hotspot, USB and Ethernet, never mobile data or VPNs. */
class LocalAddresses(
    private val connectivity: ConnectivityManager,
    private val onChange: (List<String>) -> Unit,
) {
    private var last: List<String>? = null

    private val callback = object : ConnectivityManager.NetworkCallback() {
        override fun onLinkPropertiesChanged(network: Network, properties: LinkProperties) = refresh()
        override fun onLost(network: Network) = refresh()
    }

    fun start() {
        val anyNetwork = NetworkRequest.Builder().removeCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN).build()
        connectivity.registerNetworkCallback(anyNetwork, callback)
        refresh()
    }

    fun stop() = connectivity.unregisterNetworkCallback(callback)

    @Synchronized
    fun refresh() {
        val current = current()
        if (current != last) {
            last = current
            onChange(current)
        }
    }

    private fun current(): List<String> = try {
        NetworkInterface.getNetworkInterfaces().asSequence()
            .filter { it.isUp && LOCAL_INTERFACE.containsMatchIn(it.name) }
            .sortedBy { it.name.startsWith("wlan").not() }
            .flatMap { it.inetAddresses.asSequence() }
            .filter { it is Inet4Address && it.isSiteLocalAddress }
            .mapNotNull { it.hostAddress }
            .toList()
    } catch (_: SocketException) {
        emptyList()
    }

    private companion object {
        val LOCAL_INTERFACE = Regex("^(wlan|swlan|ap|softap|eth|usb|rndis|ncm)")
    }
}
