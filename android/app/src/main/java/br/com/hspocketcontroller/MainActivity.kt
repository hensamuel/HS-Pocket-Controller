package br.com.hspocketcontroller

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val prefs = getSharedPreferences("hpc", MODE_PRIVATE)
        setContent {
            MaterialTheme(colorScheme = darkColorScheme(primary=Color(0xFFB68BFF), background=Color(0xFF131018), surface=Color(0xFF201927))) {
                var host by remember { mutableStateOf(prefs.getString("host", "") ?: "") }
                var port by remember { mutableStateOf(prefs.getString("port", "47620") ?: "47620") }
                var code by remember { mutableStateOf(prefs.getString("pairing", "") ?: "") }
                var message by remember { mutableStateOf("") }
                var advanced by remember { mutableStateOf(false) }
                var cameraOpen by remember { mutableStateOf(false) }
                var camera by remember { mutableStateOf(CameraSettings.fromValues(
                    prefs.getString("camera_mode",null),prefs.getFloat("camera_gain",1f),
                    prefs.getFloat("camera_deadzone",0.10f),prefs.getFloat("camera_curve",1f),
                    prefs.getFloat("mouse_gain",1f),prefs.getBoolean("camera_invert_y",false))) }
                fun saveCamera(next:CameraSettings){
                    camera=next
                    prefs.edit().putString("camera_mode",next.mode.name).putFloat("camera_gain",next.gain)
                        .putFloat("camera_deadzone",next.deadzone).putFloat("camera_curve",next.curve)
                        .putFloat("mouse_gain",next.mouseGain).putBoolean("camera_invert_y",next.invertY).apply()
                }
                fun connect(h:String, p:String, k:String) {
                    try {
                        val number=p.toInt();require(number in 1..65535 && h.isNotBlank()){"Confira o endereço e a porta"}
                        Protocol.token(k)
                        host=h.trim();port=p;code=k
                        prefs.edit().putString("host",host).putString("port",port).putString("pairing",code).apply()
                        message=""
                        startActivity(Intent(this@MainActivity,PadActivity::class.java).putExtra("host",host).putExtra("port",number).putExtra("code",code))
                    }catch(e:Exception){message=e.message ?: "Dados inválidos"}
                }
                val scan=rememberLauncherForActivityResult(ScanContract()){result->
                    result.contents?.let { raw ->
                        try {
                            val uri=Uri.parse(raw)
                            require(uri.scheme=="hpc" && uri.host=="pair"){"QR Code não pertence ao HPC"}
                            val h=uri.getQueryParameter("host") ?: error("Endereço ausente")
                            val p=uri.getQueryParameter("port") ?: error("Porta ausente")
                            val k=uri.getQueryParameter("key") ?: error("Chave ausente")
                            connect(h,p,k)
                        }catch(e:Exception){message=e.message ?: "QR Code inválido"}
                    }
                }
                Surface(Modifier.fillMaxSize()) {
                    Column(Modifier.safeDrawingPadding().padding(24.dp).verticalScroll(rememberScrollState()), verticalArrangement=Arrangement.spacedBy(14.dp)) {
                        Text("HS Pocket Controller",style=MaterialTheme.typography.headlineMedium)
                        Text("v0.3.0-dev · Controle para PC",color=MaterialTheme.colorScheme.primary)
                        Card(Modifier.fillMaxWidth()){Column(Modifier.padding(16.dp),verticalArrangement=Arrangement.spacedBy(8.dp)){
                            Text("Câmera: "+camera.mode.title,style=MaterialTheme.typography.titleMedium)
                            TextButton(onClick={cameraOpen=!cameraOpen}){Text(if(cameraOpen)"Ocultar ajustes" else "Configurar câmera")}
                            if(cameraOpen){
                                CameraMode.values().forEach{mode->
                                    Row(Modifier.fillMaxWidth(),verticalAlignment=androidx.compose.ui.Alignment.CenterVertically){
                                        RadioButton(selected=camera.mode==mode,onClick={saveCamera(camera.copy(mode=mode))})
                                        Text(mode.title)
                                    }
                                }
                                when(camera.mode){
                                    CameraMode.LINEAR->Text("Resposta direta do analógico; o jogo controla a velocidade de rotação.")
                                    CameraMode.CUSTOM->{
                                        Text("Sensibilidade: "+String.format(java.util.Locale("pt","BR"),"%.2f",camera.gain))
                                        Slider(value=camera.gain,onValueChange={saveCamera(camera.copy(gain=it))},valueRange=0.5f..3f)
                                        Text("Zona morta: "+(camera.deadzone*100).toInt()+"%")
                                        Slider(value=camera.deadzone,onValueChange={saveCamera(camera.copy(deadzone=it))},valueRange=0f..0.35f)
                                        Text("Curva: "+String.format(java.util.Locale("pt","BR"),"%.2f",camera.curve))
                                        Slider(value=camera.curve,onValueChange={saveCamera(camera.copy(curve=it))},valueRange=0.5f..2.5f)
                                        Text("Curva menor que 1: mais resposta perto do centro.")
                                    }
                                    CameraMode.MOUSE->{
                                        Text("Sensibilidade do mouse: "+String.format(java.util.Locale("pt","BR"),"%.2f",camera.mouseGain))
                                        Slider(value=camera.mouseGain,onValueChange={saveCamera(camera.copy(mouseGain=it))},valueRange=0.25f..4f)
                                        Text("Linux: arraste na região direita para mover o mouse. Atualize o receptor. O jogo deve aceitar mouse e gamepad juntos.")
                                    }
                                }
                                Row(Modifier.fillMaxWidth(),verticalAlignment=androidx.compose.ui.Alignment.CenterVertically){
                                    Text("Inverter eixo vertical",Modifier.weight(1f))
                                    Switch(checked=camera.invertY,onCheckedChange={saveCamera(camera.copy(invertY=it))})
                                }
                                TextButton(onClick={saveCamera(CameraSettings())}){Text("Restaurar padrão")}
                            }
                        }}
                        if(code.isNotBlank() && host.isNotBlank()){
                            Card(Modifier.fillMaxWidth()){Column(Modifier.padding(16.dp),verticalArrangement=Arrangement.spacedBy(8.dp)){
                                Text("Computador salvo",style=MaterialTheme.typography.titleMedium)
                                Text(host)
                                Button(onClick={connect(host,port,code)},modifier=Modifier.fillMaxWidth()){Text("Conectar e jogar")}
                                TextButton(onClick={prefs.edit().remove("pairing").remove("host").remove("port").apply();host="";port="47620";code="";message=""}){Text("Esquecer computador")}
                            }}
                        }
                        Text("No receptor do PC, ative o Wi-Fi (ou ADB) e toque em Parear celular.")
                        Button(onClick={scan.launch(ScanOptions().setDesiredBarcodeFormats(ScanOptions.QR_CODE).setPrompt("Escaneie o QR Code do seu computador").setBeepEnabled(false).setOrientationLocked(false))},modifier=Modifier.fillMaxWidth()){Text("Escanear QR Code")}
                        TextButton(onClick={advanced=!advanced}){Text(if(advanced)"Ocultar opções avançadas" else "Conexão manual / avançada")}
                        if(advanced){
                            OutlinedTextField(host,{host=it},label={Text("IP do computador")},singleLine=true,modifier=Modifier.fillMaxWidth())
                            OutlinedTextField(port,{port=it},label={Text("Porta")},keyboardOptions=KeyboardOptions(keyboardType=KeyboardType.Number),singleLine=true,modifier=Modifier.fillMaxWidth())
                            OutlinedTextField(code,{code=it},label={Text("Chave de conexão")},visualTransformation=PasswordVisualTransformation(),singleLine=true,modifier=Modifier.fillMaxWidth())
                            OutlinedButton(onClick={connect(host,port,code)},modifier=Modifier.fillMaxWidth()){Text("Conectar manualmente")}
                        }
                        if(message.isNotEmpty())Text(message,color=MaterialTheme.colorScheme.error)
                        HorizontalDivider()
                        Text("Volume + / −: LB / RB. A tecla lateral encerra o modo controle ao desligar a tela. O botão Sair permanece disponível.")
                    }
                }
            }
        }
    }
}
