package br.com.hspocketcontroller

import java.io.DataInputStream
import java.net.InetSocketAddress
import java.net.Socket
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

class Connection(private val host: String, private val port: Int, private val token: ByteArray, private val status: (String, Boolean) -> Unit) {
    private val running = AtomicBoolean(true)
    private val queue = ArrayBlockingQueue<PadState>(128)
    @Volatile private var socket: Socket? = null
    @Volatile private var latest = PadState()
    fun send(state: PadState) {
        if (!running.get()) return
        if (state == latest) return
        latest = state
        // Em sobrecarga, encerra em vez de perder solturas ou manter comandos antigos.
        if (!queue.offer(state)) { close(); status("Fila de entrada excedida", false) }
    }
    fun start() { Thread({ work() }, "HPC-network").start() }
    fun close() { running.set(false); try { socket?.close() } catch (_: Exception) {} }
    private fun work() {
        try {
            Socket().use { s ->
                socket = s
                if (!running.get()) return
                s.tcpNoDelay = true
                s.connect(InetSocketAddress(host,port), 4000)
                s.soTimeout = 4000
                val input = DataInputStream(s.getInputStream())
                val output = s.getOutputStream()
                val hello = ByteArray(36); input.readFully(hello)
                require(hello.copyOfRange(0,4).contentEquals(Protocol.magic)) { "Protocolo incompatível" }
                val clientRandom = ByteArray(32).also { java.security.SecureRandom().nextBytes(it) }
                output.write(clientRandom)
                val challenge = hello.copyOfRange(4,36) + clientRandom
                val tx = Protocol.key(token,challenge,"client")
                val rx = Protocol.key(token,challenge,"server")
                output.write(Protocol.crypt(tx,0,ByteArray(16),true))
                val ack = ByteArray(17); input.readFully(ack)
                require(Protocol.crypt(rx,0,ack,false).contentEquals(byteArrayOf(1))) { "Pareamento recusado" }
                status("Conectado",true)
                var seq = 1L
                var current = PadState()
                while (running.get()) {
                    current = queue.poll(20,TimeUnit.MILLISECONDS) ?: current
                    output.write(Protocol.crypt(tx,seq++,current.encode(),true))
                }
            }
        } catch (e: Exception) {
            if (running.get()) status("Conexão encerrada: ${e.message ?: e.javaClass.simpleName}",false)
        } finally { running.set(false); socket = null }
    }
}
