import br.com.hspocketcontroller.*
fun ByteArray.hex()=joinToString(""){"%02x".format(it.toInt() and 255)}
fun main(){
    check(Protocol.token("01".repeat(32)).contentEquals(ByteArray(32){1}))
    check(runCatching{Protocol.token("invalid")}.isFailure)
    val s=PadState(0x4021,32767,-32767,12,-34,255,17)
    check(s.encode().hex()=="000040217fff8001000cffde00ff0011")
    val k=Protocol.key(ByteArray(32){1},ByteArray(64){2},"client")
    val data=Protocol.crypt(k,1,s.encode(),true)
    check(Protocol.crypt(k,1,data,false).contentEquals(s.encode()))
    check(runCatching{Protocol.crypt(k,2,data,false)}.isFailure)
    println("KEY="+k.hex());println("PACKET="+data.hex());println("5 verificações Kotlin OK")
}
