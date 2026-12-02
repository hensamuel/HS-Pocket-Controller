package br.com.hspocketcontroller

import android.content.Context
import android.graphics.*
import android.view.MotionEvent
import android.view.View
import kotlin.math.*

class PadView(context: Context, private val emit:(PadState)->Unit, private val exit:()->Unit, private val camera:CameraSettings, private val moveMouse:(Int,Int)->Unit): View(context) {
    var status="Conectando…"
    var connected=false
    private val paint=Paint(Paint.ANTI_ALIAS_FLAG)
    private val fingers=mutableMapOf<Int,Finger>()
    private var physical=0
    private var state=PadState()
    private data class Button(val name:String,val x:Float,val y:Float,val w:Float,val h:Float,val bit:Int)
    private data class Finger(val target:Int,var x:Float,var y:Float)
    // Coordenadas em uma superfície lógica de 1000 × 480.
    private val buttons=listOf(
        Button("LB",110f,52f,115f,52f,4),Button("LT",245f,52f,100f,52f,16),Button("RT",755f,52f,100f,52f,17),Button("RB",890f,52f,115f,52f,5),
        Button("↑",145f,268f,65f,60f,11),Button("↓",145f,388f,65f,60f,12),Button("←",80f,328f,65f,60f,13),Button("→",210f,328f,65f,60f,14),
        Button("Y",855f,126f,68f,65f,3),Button("X",785f,191f,68f,65f,2),Button("B",925f,191f,68f,65f,1),Button("A",855f,256f,68f,65f,0),
        Button("BACK",415f,150f,105f,45f,6),Button("START",585f,150f,105f,45f,7),Button("HOME",500f,212f,92f,45f,8),Button("L3",310f,418f,80f,48f,9),Button("R3",690f,418f,80f,48f,10))
    private val sticks=listOf(310f to 195f,690f to 320f)
    private val radius=78f
    private val mouse=MouseMotion()
    private fun mouseArea(x:Float,y:Float)=x in 540f..985f && y in 290f..392f
    private fun transform(): Triple<Float,Float,Float> { val s=min(width/1000f,height/480f).coerceAtLeast(0.001f); return Triple(s,(width-1000*s)/2,(height-480*s)/2) }
    private fun label(c:Canvas,s:String,x:Float,y:Float,size:Float,color:Int=0xfff4eaff.toInt()) { paint.color=color; paint.textAlign=Paint.Align.CENTER; paint.textSize=size; c.drawText(s,x,y-(paint.ascent()+paint.descent())/2,paint) }
    override fun onDraw(canvas:Canvas) {
        super.onDraw(canvas); canvas.drawColor(0xff131018.toInt()); val (s,ox,oy)=transform(); canvas.save(); canvas.translate(ox,oy); canvas.scale(s,s)
        for(b in buttons) { val active=if(b.bit==16) state.lt>0 else if(b.bit==17) state.rt>0 else state.buttons and (1 shl b.bit)!=0; paint.color=if(active) 0xff7951bd.toInt() else 0xff33283e.toInt(); canvas.drawRoundRect(b.x-b.w/2,b.y-b.h/2,b.x+b.w/2,b.y+b.h/2,13f,13f,paint); label(canvas,b.name,b.x,b.y,24f) }
        for((i,center) in sticks.withIndex()) { if(i==1 && camera.mode==CameraMode.MOUSE)continue; val (x,y)=center; paint.color=0xff33283e.toInt(); canvas.drawCircle(x,y,radius,paint); paint.color=0xffad80ff.toInt(); val vx=if(i==0)state.lx else state.rx; val vy=if(i==0)state.ly else state.ry; canvas.drawCircle(x+vx/32767f*52f,y+vy/32767f*52f,27f,paint) }
        if(camera.mode==CameraMode.MOUSE){
            paint.color=0xff33283e.toInt();canvas.drawRoundRect(540f,290f,985f,392f,16f,16f,paint)
            label(canvas,"ÁREA DA CÂMERA",762f,322f,22f)
            label(canvas,"Arraste o dedo",762f,353f,16f)
        }
        label(canvas,status.take(55),500f,40f,22f,if(connected)0xffa7e6b5.toInt() else 0xffe8c5a0.toInt()); label(canvas,"VOL+ / VOL−: LB / RB",500f,70f,16f)
        paint.color=0xff59324b.toInt(); canvas.drawRoundRect(865f,405f,985f,465f,12f,12f,paint); label(canvas,"SAIR",925f,435f,23f); canvas.restore()
    }
    private fun target(x:Float,y:Float):Int { for((i,b) in buttons.withIndex()) if(abs(x-b.x)<=b.w/2 && abs(y-b.y)<=b.h/2)return i; if(camera.mode==CameraMode.MOUSE && mouseArea(x,y))return 102; for((i,p) in sticks.withIndex()) if(!(i==1 && camera.mode==CameraMode.MOUSE) && hypot(x-p.first,y-p.second)<=radius+12) return 100+i; return -1 }
    override fun onTouchEvent(event:MotionEvent):Boolean {
        val (s,ox,oy)=transform(); val index=event.actionIndex
        fun x(i:Int)=(event.getX(i)-ox)/s
        fun y(i:Int)=(event.getY(i)-oy)/s
        var mx=0;var my=0
        fun move(i:Int){
            fingers[event.getPointerId(i)]?.let{f->
                val px=x(i);val py=y(i)
                if(f.target==102 && connected){
                    val (dx,dy)=mouse.add(px-f.x,py-f.y,camera.mouseGain,camera.invertY)
                    mx+=dx;my+=dy
                }
                f.x=px;f.y=py
            }
        }
        when(event.actionMasked) {
            MotionEvent.ACTION_DOWN,MotionEvent.ACTION_POINTER_DOWN -> { val px=x(index);val py=y(index);if(px in 865f..985f && py in 405f..465f){exit();return true}; if(connected) {val t=target(px,py); if(t>=0 && (t<100 || fingers.values.none{it.target==t})){if(t==102)mouse.reset();fingers[event.getPointerId(index)]=Finger(t,px,py)}} }
            MotionEvent.ACTION_MOVE -> for(i in 0 until event.pointerCount) move(i)
            MotionEvent.ACTION_UP,MotionEvent.ACTION_POINTER_UP -> {move(index);fingers.remove(event.getPointerId(index));if(fingers.values.none{it.target==102})mouse.reset()}
            MotionEvent.ACTION_CANCEL -> {fingers.clear();mouse.reset()}
        }
        update(); if(connected && (mx!=0 || my!=0))moveMouse(mx,my); return true
    }
    fun volume(up:Boolean,down:Boolean) { val mask=1 shl (if(up)4 else 5);physical=if(down && connected) physical or mask else physical and mask.inv();update() }
    fun reset(){fingers.clear();mouse.reset();physical=0;update()}
    private fun update(){var bits=physical;var lx=0;var ly=0;var rx=0;var ry=0;var lt=0;var rt=0
        for(f in fingers.values){ if(f.target<100){val bit=buttons[f.target].bit; when(bit){16->lt=255;17->rt=255;else->bits=bits or (1 shl bit)}}else if(f.target!=102){val (x,y)=sticks[f.target-100];val dx=(f.x-x)/radius;val dy=(f.y-y)/radius;val len=max(1f,hypot(dx,dy));val ax=(dx/len*32767).roundToInt();val ay=(dy/len*32767).roundToInt();if(f.target==100){lx=ax;ly=ay}else{val (cx,cy)=camera.stick(dx,dy);rx=cx;ry=cy}} }
        val next=PadState(bits,lx,ly,rx,ry,lt,rt);if(next!=state){state=next;emit(next);invalidate()}
    }
}
