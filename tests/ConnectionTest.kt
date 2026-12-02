import br.com.hspocketcontroller.*
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
fun main(args:Array<String>){
    val latch=CountDownLatch(1);val fail=CountDownLatch(1)
    val conn=Connection("127.0.0.1",args[0].toInt(),ByteArray(32){1}){msg,ok->println(msg);if(ok)latch.countDown() else fail.countDown()}
    conn.start();check(latch.await(5,TimeUnit.SECONDS));conn.send(PadState(buttons=1,lx=2000));conn.moveMouse(12,-8);conn.moveMouse(3,2);conn.send(PadState());Thread.sleep(150);conn.close();println("Integração Kotlin OK")
}
