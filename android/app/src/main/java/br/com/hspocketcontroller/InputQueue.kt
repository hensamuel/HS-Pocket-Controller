package br.com.hspocketcontroller

import java.util.ArrayDeque

// Acesso serializado pelo lock da Connection. Movimento relativo é um evento,
// nunca um estado: não deve ser repetido pelo heartbeat nem deduplicado.
internal data class InputFrame(val state:PadState,val dx:Int=0,val dy:Int=0,
                               val created:Long=System.nanoTime()) {
    val relative get()=dx!=0||dy!=0
    fun encode():ByteArray=if(relative) state.copy(buttons=state.buttons or 0x8000,rx=dx,ry=dy).encode() else state.encode()
}
internal class InputQueue(private val capacity:Int=32) {
    private val pending=ArrayDeque<InputFrame>()
    fun clear()=pending.clear()
    fun poll():InputFrame?=pending.pollFirst()
    fun offer(frame:InputFrame):Boolean {
        val last=pending.peekLast()
        if(last!=null){
            if(!frame.relative && !last.relative && last.state.buttons==frame.state.buttons &&
                last.state.lt==frame.state.lt && last.state.rt==frame.state.rt){
                pending.removeLast()
                pending.addLast(frame.copy(created=last.created))
                return true
            }
            if(frame.relative && last.relative && last.state==frame.state){
                val x=last.dx+frame.dx;val y=last.dy+frame.dy
                if(x in -32767..32767 && y in -32767..32767){
                    pending.removeLast()
                    // Mesmo se os deslocamentos se cancelarem, preserve o estado associado.
                    pending.addLast(last.copy(dx=x,dy=y))
                    return true
                }
            }
        }
        if(pending.size>=capacity)return false
        pending.addLast(frame);return true
    }
}
