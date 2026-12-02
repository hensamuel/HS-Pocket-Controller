package br.com.hspocketcontroller

import java.io.DataInputStream
import java.net.InetSocketAddress
import java.net.Socket
import java.security.SecureRandom
import java.util.concurrent.atomic.AtomicBoolean

// Estados completos: fila de transições limitada, heartbeat em thread de rede,
// watchdog separado para fechar escritas bloqueadas e reconexão sem reinjetar comandos.
class Connection(private val host: String, private val port: Int, private val token: ByteArray,
                 private val status: (String, Boolean) -> Unit) {
    private val running = AtomicBoolean(true)
    private val started = AtomicBoolean(false)
    private val lock = java.lang.Object()
    private val queue = InputQueue(32)
    @Volatile private var socket: Socket? = null
    @Volatile private var ready = false
    @Volatile private var lastProgress = 0L
    private var latest = PadState()

    fun send(state:PadState)=synchronized(lock){
        if(!running.get() || !ready || state==latest)return@synchronized
        latest=state
        enqueue(InputFrame(state))
    }
    fun moveMouse(dx:Int,dy:Int)=synchronized(lock){
        if(!running.get() || !ready || (dx==0 && dy==0))return@synchronized
        enqueue(InputFrame(latest.copy(rx=0,ry=0),dx.coerceIn(-32767,32767),dy.coerceIn(-32767,32767)))
    }
    private fun enqueue(frame:InputFrame){
        if(!queue.offer(frame)){
            ready=false;queue.clear();latest=PadState()
            try{socket?.close()}catch(_:Exception){}
        }
        lock.notifyAll()
    }
    private fun reset(connected:Boolean)=synchronized(lock){
        ready=connected && running.get()
        queue.clear();latest=PadState();lock.notifyAll()
    }
    private fun nextFrame():InputFrame?=synchronized(lock){
        var frame=queue.poll()
        if(frame==null && running.get() && ready){lock.wait(20);frame=queue.poll()}
        frame
    }
    fun start() {
        if (!started.compareAndSet(false, true)) return
        Thread({ work() }, "HPC-network").start()
        Thread({
            while (running.get()) {
                synchronized(lock){
                    val s=socket
                    if(ready && s!=null && elapsedMs(lastProgress)>2000){
                        reset(false)
                        try{s.close()}catch(_: Exception){}
                    }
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
                        val next = nextFrame()
                        if (next != null) {
                            if (elapsedMs(next.created) > 150) throw java.io.IOException("Fila de entradas atrasada")
                            current = next.state
                        }
                        if (!running.get() || !ready) break
                        output.write(Protocol.crypt(tx,seq++,next?.encode() ?: current.encode(),true))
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
