import br.com.hspocketcontroller.*
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger

fun main(args:Array<String>) {
    val connected=CountDownLatch(2)
    val sessions=AtomicInteger(0)
    val conn=Connection("127.0.0.1",args[0].toInt(),ByteArray(32){1}){msg,ok->
        println(msg)
        if(ok){sessions.incrementAndGet();connected.countDown()}
    }
    try {
        conn.start()
        val deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(5)
        while(sessions.get()==0 && System.nanoTime()<deadline) Thread.sleep(10)
        check(sessions.get()==1)
        conn.send(PadState(buttons=1,lx=2000))
        check(connected.await(15,TimeUnit.SECONDS)){"Reconexão não ocorreu"}
        Thread.sleep(250)
        conn.send(PadState(buttons=2))
        conn.send(PadState())
        Thread.sleep(150)
    } finally {conn.close()}
    println("Reconexão Kotlin OK")
}
