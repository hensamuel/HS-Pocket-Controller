package br.com.hspocketcontroller

fun main(){
    check(CameraSettings().stick(0.5f,0f).first in 16383..16384)
    check(CameraSettings(CameraMode.CUSTOM,deadzone=0.2f).stick(0.1f,0f)==(0 to 0))
    check(CameraSettings(CameraMode.CUSTOM,curve=0.5f,deadzone=0f).stick(0.25f,0f).first>CameraSettings().stick(0.25f,0f).first)
    check(CameraSettings(invertY=true).stick(0f,1f).second == -32767)
    val motion=MouseMotion()
    check(motion.add(0.4f,0f,1f,false)==(0 to 0))
    check(motion.add(0.7f,0f,1f,false)==(1 to 0))
    val q=InputQueue()
    check(q.offer(InputFrame(PadState(buttons=1))))
    check(q.offer(InputFrame(PadState(buttons=1),4,-2)))
    check(q.offer(InputFrame(PadState(buttons=1),6,-3)))
    check(q.offer(InputFrame(PadState())))
    check(q.poll()!!.state.buttons==1)
    val frame=q.poll()!!;check(frame.dx==10 && frame.dy==-5)
    val bytes=java.nio.ByteBuffer.wrap(frame.encode())
    check(bytes.int==0x8001);bytes.short;bytes.short;check(bytes.short.toInt()==10);check(bytes.short.toInt()==-5)
    check(q.poll()!!.state==PadState());check(q.poll()==null)
    val tiny=InputQueue(1);check(tiny.offer(InputFrame(PadState(buttons=1))));check(!tiny.offer(InputFrame(PadState())))
    println("Câmera e fila: OK")
}
