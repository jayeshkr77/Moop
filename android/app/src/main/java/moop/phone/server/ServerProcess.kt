package moop.phone.server

import java.io.File
import java.io.IOException
import java.util.concurrent.Executors
import kotlin.concurrent.thread

/** Runs the server program and exchanges one JSON message per line with it. */
class ServerProcess(
    private val onMessage: (ServerMessage) -> Unit,
    /** Called once if the server ends without [stop]. */
    private val onExit: (details: String) -> Unit,
) {
    private val writer = Executors.newSingleThreadExecutor()
    private var process: Process? = null
    @Volatile private var stopping = false

    fun start(program: File, arguments: List<String>) {
        val process = ProcessBuilder(listOf(program.path) + arguments).start()
        this.process = process
        var errors = ""
        val errorReader = thread(name = "server-errors") {
            process.errorStream.bufferedReader().forEachLine { errors = (errors + it + "\n").takeLast(2000) }
        }
        thread(name = "server-output") {
            try {
                process.inputStream.bufferedReader().forEachLine { onMessage(ServerMessage.parse(it)) }
            } catch (_: IOException) {
                // The pipe closes when the process is destroyed.
            }
            val code = process.waitFor()
            errorReader.join()
            if (!stopping) onExit(errors.trim().ifEmpty { "Exit code $code" })
        }
    }

    fun send(command: ServerCommand) {
        // A thumbnail may finish after the server was stopped.
        if (stopping) return
        writer.execute {
            try {
                process?.outputStream?.run {
                    write((command.toJson() + "\n").toByteArray())
                    flush()
                }
            } catch (_: IOException) {
                // The server is gone. onExit reports it.
            }
        }
    }

    fun stop() {
        stopping = true
        writer.shutdown()
        process?.destroy()
    }
}
