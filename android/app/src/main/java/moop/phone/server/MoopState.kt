package moop.phone.server

import android.os.Handler
import android.os.Looper

data class MoopState(
    val running: Boolean = false,
    val port: Int? = null,
    val addresses: List<String> = emptyList(),
    val pending: List<PendingBrowser> = emptyList(),
    val approved: List<ApprovedBrowser> = emptyList(),
    val problem: String? = null,
)

/** The current state, shared between the service that changes it and the screen that shows it. */
object StateStore {
    private val main = Handler(Looper.getMainLooper())
    private val observers = mutableSetOf<(MoopState) -> Unit>()

    var state = MoopState()
        private set

    /** Observers are called on the main thread, immediately and then after every change. */
    fun observe(observer: (MoopState) -> Unit) {
        observers += observer
        observer(state)
    }

    fun remove(observer: (MoopState) -> Unit) {
        observers -= observer
    }

    /** Safe from any thread. */
    fun update(change: (MoopState) -> MoopState) {
        main.post {
            val next = change(state)
            if (next != state) {
                state = next
                observers.toList().forEach { it(next) }
            }
        }
    }
}
