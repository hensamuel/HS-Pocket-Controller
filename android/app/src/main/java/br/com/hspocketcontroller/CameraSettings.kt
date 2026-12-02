package br.com.hspocketcontroller

import kotlin.math.*

enum class CameraMode(val title:String) {
    LINEAR("Analógico linear"), CUSTOM("Analógico personalizado"), MOUSE("Mouse relativo (Linux)")
}
data class CameraSettings(val mode:CameraMode=CameraMode.LINEAR, val gain:Float=1f,
                          val deadzone:Float=0.10f, val curve:Float=1f,
                          val mouseGain:Float=1f, val invertY:Boolean=false) {
    fun stick(dx:Float,dy:Float):Pair<Int,Int> {
        val length=hypot(dx,dy)
        if(length<=0f) return 0 to 0
        val custom=mode==CameraMode.CUSTOM
        val d=if(custom) deadzone.coerceIn(0f,0.35f) else 0f
        val magnitude=((length.coerceAtMost(1f)-d)/(1f-d)).coerceIn(0f,1f)
        val response=if(custom) (magnitude.pow(curve.coerceIn(0.5f,2.5f))*gain.coerceIn(0.5f,3f)).coerceAtMost(1f) else magnitude
        val y=if(invertY) -dy else dy
        return (dx/length*response*32767).roundToInt() to (y/length*response*32767).roundToInt()
    }
    companion object {
        fun fromValues(mode:String?,gain:Float,deadzone:Float,curve:Float,mouseGain:Float,invertY:Boolean):CameraSettings =
            CameraSettings(CameraMode.values().firstOrNull{it.name==mode}?:CameraMode.LINEAR,
                gain.coerceIn(0.5f,3f),deadzone.coerceIn(0f,0.35f),curve.coerceIn(0.5f,2.5f),mouseGain.coerceIn(0.25f,4f),invertY)
    }
}
// Mantém frações de movimento em vez de arredondar cada evento de toque.
class MouseMotion {
    private var x=0f
    private var y=0f
    fun add(dx:Float,dy:Float,gain:Float,invertY:Boolean):Pair<Int,Int> {
        x+=dx*gain;y+=dy*gain*(if(invertY)-1 else 1)
        val ix=x.toInt().coerceIn(-32767,32767);val iy=y.toInt().coerceIn(-32767,32767)
        x-=ix;y-=iy
        return ix to iy
    }
    fun reset(){x=0f;y=0f}
}
