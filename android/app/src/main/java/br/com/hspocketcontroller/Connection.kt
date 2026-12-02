package br.com.hspocketcontroller

import java.io.DataInputStream
import java.net.InetSocketAddress
import java.net.Socket
import java.security.SecureRandom
import java.util.concurrent.LinkedBlockingDeque
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

// Estados completos: fila de transições limitada, heartbeat em thread de rede,
// watchdog separado para fechar escritas bloqueadas e reconexão sem reinjetar comandos.
class Connection(private val host: String, private val port: Int, private val token: ByteArray,
                 private val status: (String, Boolean) -> Unit) {
    private val running = AtomicBoolean(true)
    private val started = AtomicBoolean(false)
    private val lock = Any()
    private data class Queued(val state: PadState, val created: Long = System.nanoTime())
    private val queue = LinkedBlockingDeque<Queued>(32)
    @Volatile private var socket: Socket? = null
    @Volatile private var ready = false
    @Volatile private var lastProgress = 0L
    private var latest = PadState()

    fun send(state: PadState) {
        synchronized(lock) {
            if (!running.get() || !ready || state == latest) return
            latest = state
            // Consolida movimentos consecutivos sem apagar pressionamentos, solturas ou gatilhos.
            val tail = queue.peekLast()?.state
            if (tail != null && tail.buttons == state.buttons && tail.lt == state.lt && tail.rt == state.rt) {
                queue.pollLast()
            }
            if (!queue.offerLast(Queued(state))) {
                ready = false
                queue.clear()
                latest = PadState()
                try { socket?.close() } catch (_: Exception) {}
            }
        }
    }
    private fun reset(connected: Boolean) = synchronized(lock) {
        ready = connected && running.get()
        queue.clear()
        latest = PadState()
    }
    fun start() {
        if (!started.compareAndSet(false, true)) return
        Thread({ work() }, "HPC-network").start()
        Thread({
            while (running.get()) {
                val s = socket
                if (ready && s != null && elapsedMs(lastProgress) > 2000) {
                    reset(false)
                    try { s.close() } catch (_: Exception) {}
                }
                try { Thread.sleep(100) } catch (_: InterruptedException) { break }
            }
        }, "HPC-watchdog").start()
    }
    fun close() {
        running.set(false)
        reset(false)
        try { socket?.close() } catch (_: Exception) {}
    }
    private fun elapsedMs(since: Long) = (System.nanoTime() - since) / 1_000_000
    private fun work() {
        var attempt = 0
        while (running.get()) {
            reset(false)
            var authenticated = false
            try {
                Socket().use { s ->
                    socket = s
                    if (!running.get()) return
                    s.tcpNoDelay = true
                    s.keepAlive = true
                    s.connect(InetSocketAddress(host, port), 4000)
                    s.soTimeout = 4000
                    val input = DataInputStream(s.getInputStream())
                    val output = s.getOutputStream()
                    val hello = ByteArray(36); input.readFully(hello)
                    require(hello.copyOfRange(0, 4).contentEquals(Protocol.magic)) { "Protocolo incompatível" }
                    val clientRandom = ByteArray(32).also { SecureRandom().nextBytes(it) }
                    output.write(clientRandom)
                    val challenge = hello.copyOfRange(4,36) + clientRandom
                    val tx = Protocol.key(token,challenge,"client")
                    val rx = Protocol.key(token,challenge,"server")
                    output.write(Protocol.crypt(tx,0,ByteArray(16),true))
                    val ack = ByteArray(17); input.readFully(ack)
                    require(Protocol.crypt(rx,0,ack,false).contentEquals(byteArrayOf(1))) { "Pareamento recusado" }
                    authenticated = true
                    attempt = 0
                    lastProgress = System.nanoTime()
                    var seq = 1L
                    var current = PadState()
                    output.write(Protocol.crypt(tx,seq++,current.encode(),true))
                    lastProgress = System.nanoTime()
                    reset(true)
                    status("Conectado",true)
                    while (running.get() && ready) {
                        val next = queue.pollFirst(20,TimeUnit.MILLISECONDS)
                        if (next != null) {
                            if (elapsedMs(next.created) > 150) throw java.io.IOException("Fila de entradas atrasada")
                            current = next.state
                        }
                        if (!running.get() || !ready) break
                        output.write(Protocol.crypt(tx,seq++,current.encode(),true))
                        lastProgress = System.nanoTime()
                    }
                }
            } catch (e: Exception) {
                reset(false)
                if (running.get()) {
                    System.err.println("[HPC] Falha na sessão (autenticado=$authenticated): $e")
                    val reason = when(e) {
                        is java.net.SocketTimeoutException -> "Tempo de conexão excedido"
                        is javax.crypto.AEADBadTagException -> "Autenticação inválida"
                        is java.net.ConnectException -> "Receptor indisponível"
                        is java.io.IOException -> "Comunicação interrompida"
                        else -> e.message ?: "Falha de conexão"
                    }
                    status("$reason · Reconectando…",false)
                }
            } finally { reset(false); socket = null }
            if (!running.get()) break
            if (authenticated) status("Reconectando…",false)
            attempt = (attempt + 1).coerceAtMost(5)
            repeat(attempt * 5) { if (running.get()) Thread.sleep(100) }
        }
    }
}
