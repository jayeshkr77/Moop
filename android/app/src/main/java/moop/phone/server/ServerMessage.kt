package moop.phone.server

import org.json.JSONArray
import org.json.JSONObject

data class PendingBrowser(val id: String, val code: String, val label: String)

data class ApprovedBrowser(val id: String, val label: String, val approvedAtSeconds: Long)

/** What the server tells the app. Mirrors `Event` in server/crates/app/src/control.rs. */
sealed interface ServerMessage {
    data class Ready(val port: Int) : ServerMessage
    data class Browsers(val pending: List<PendingBrowser>, val approved: List<ApprovedBrowser>) : ServerMessage
    /** Asks for a small picture of [source], answered with [ServerCommand.Thumbnail]. */
    data class Thumbnail(val id: Long, val source: String, val output: String, val size: Int) : ServerMessage
    /** Whether anyone has the system monitor open. */
    data class Watch(val on: Boolean) : ServerMessage
    data class Failure(val message: String) : ServerMessage

    companion object {
        fun parse(line: String): ServerMessage {
            val json = JSONObject(line)
            return when (val type = json.getString("type")) {
                "ready" -> Ready(json.getInt("port"))
                "browsers" -> Browsers(
                    json.getJSONArray("pending").map {
                        PendingBrowser(it.getString("id"), it.getString("code"), it.getString("label"))
                    },
                    json.getJSONArray("approved").map {
                        ApprovedBrowser(it.getString("id"), it.getString("label"), it.getLong("approved_at"))
                    },
                )
                "thumbnail" -> Thumbnail(
                    json.getLong("id"), json.getString("source"), json.getString("output"), json.getInt("size"),
                )
                "watch" -> Watch(json.getBoolean("on"))
                "error" -> Failure(json.getString("message"))
                else -> Failure("Unknown message: $type")
            }
        }

        private fun <T> JSONArray.map(convert: (JSONObject) -> T) = List(length()) { convert(getJSONObject(it)) }
    }
}

/** What the app tells the server. Mirrors `Command` in server/crates/app/src/control.rs. */
sealed class ServerCommand(private val type: String) {
    data class Addresses(val ips: List<String>) : ServerCommand("addresses")
    data class Approve(val id: String) : ServerCommand("approve")
    data class Deny(val id: String) : ServerCommand("deny")
    data class Revoke(val id: String) : ServerCommand("revoke")
    data class Thumbnail(val id: Long, val drawn: Boolean) : ServerCommand("thumbnail")

    data class Device(val status: JSONObject) : ServerCommand("device")

    fun toJson(): String = JSONObject().put("type", type).apply {
        when (this@ServerCommand) {
            is Addresses -> put("ips", JSONArray(ips))
            is Approve -> put("id", id)
            is Deny -> put("id", id)
            is Revoke -> put("id", id)
            is Thumbnail -> put("id", id).put("drawn", drawn)
            is Device -> put("status", status)
        }
    }.toString()
}
