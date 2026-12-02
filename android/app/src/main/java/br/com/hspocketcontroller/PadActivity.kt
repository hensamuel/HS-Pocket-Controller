package br.com.hspocketcontroller

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Bundle
import android.os.Build
import android.view.*
import android.widget.Toast

class PadActivity : Activity() {
    private var conn: Connection? = null
    private lateinit var pad: PadView
    private var started = false
    private var closing = false
    private var registered = false
    private val screenOff = object: BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) { if(intent?.action == Intent.ACTION_SCREEN_OFF) leave() }
    }
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        if (Build.VERSION.SDK_INT >= 28) {
            val a=window.attributes
            a.layoutInDisplayCutoutMode=WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            window.attributes=a
        }
        val prefs=getSharedPreferences("hpc",MODE_PRIVATE)
        val camera=CameraSettings.fromValues(prefs.getString("camera_mode",null),prefs.getFloat("camera_gain",1f),
            prefs.getFloat("camera_deadzone",0.10f),prefs.getFloat("camera_curve",1f),prefs.getFloat("mouse_gain",1f),
            prefs.getBoolean("camera_invert_y",false))
        pad=PadView(this,{ conn?.send(it) },{ leave() },camera,{dx,dy->conn?.moveMouse(dx,dy)})
        setContentView(pad)
        if (Build.VERSION.SDK_INT >= 33) registerReceiver(screenOff, IntentFilter(Intent.ACTION_SCREEN_OFF), Context.RECEIVER_NOT_EXPORTED)
        else { @Suppress("DEPRECATION") registerReceiver(screenOff, IntentFilter(Intent.ACTION_SCREEN_OFF)) }
        registered = true
        immersive()
        try {
            conn=Connection(intent.getStringExtra("host") ?: error("IP ausente"),intent.getIntExtra("port",47620),Protocol.token(intent.getStringExtra("code") ?: "")) { msg, ok ->
                runOnUiThread {
                    if (!closing) {
                        if (!ok || !pad.connected) pad.reset()
                        pad.status=msg; pad.connected=ok; pad.invalidate()
                    }
                }
            }
            started=true
            conn?.start()
        } catch(e: Exception) { Toast.makeText(this,e.message,Toast.LENGTH_LONG).show(); leave() }
    }
    @Suppress("DEPRECATION") private fun immersive() {
        if(Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false)
            window.insetsController?.let { it.systemBarsBehavior=WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE; it.hide(WindowInsets.Type.systemBars()) }
        } else window.decorView.systemUiVisibility=(View.SYSTEM_UI_FLAG_FULLSCREEN or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_LAYOUT_STABLE)
    }
    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if(hasFocus) immersive() else if(::pad.isInitialized) pad.reset()
    }
    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if(::pad.isInitialized && (event.keyCode==KeyEvent.KEYCODE_VOLUME_UP || event.keyCode==KeyEvent.KEYCODE_VOLUME_DOWN)) {
            pad.volume(event.keyCode==KeyEvent.KEYCODE_VOLUME_UP,event.action==KeyEvent.ACTION_DOWN)
            return true
        }
        return super.dispatchKeyEvent(event)
    }
    @Suppress("DEPRECATION") override fun onBackPressed() { leave() }
    override fun onPause() { super.onPause(); if(started) leave() }
    override fun onDestroy() { if(registered) unregisterReceiver(screenOff); conn?.close(); super.onDestroy() }
    private fun leave() {
        if(closing) return
        closing=true
        if(::pad.isInitialized) pad.reset()
        conn?.close(); finish()
    }
}
