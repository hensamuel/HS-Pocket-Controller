package br.com.hspocketcontroller

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val prefs = getSharedPreferences("hpc", MODE_PRIVATE)
        setContent {
            MaterialTheme(colorScheme = darkColorScheme(primary=Color(0xFFB68BFF), background=Color(0xFF131018), surface=Color(0xFF201927))) {
                var host by remember { mutableStateOf(prefs.getString("host", "") ?: "") }
                var port by remember { mutableStateOf(prefs.getString("port", "47620") ?: "47620") }
                var code by remember { mutableStateOf("") }
                var message by remember { mutableStateOf("") }
                Surface(Modifier.fillMaxSize()) {
                    Column(Modifier.safeDrawingPadding().padding(24.dp).verticalScroll(rememberScrollState()), verticalArrangement=Arrangement.spacedBy(14.dp)) {
                        Text("HS Pocket Controller",style=MaterialTheme.typography.headlineMedium)
                        Text("v0.2.0-dev · Controle para PC",color=MaterialTheme.colorScheme.primary)
                        Text("Abra o receptor no computador e informe o endereço e a chave de conexão. Use apenas uma rede confiável.")
                        OutlinedTextField(host,{host=it},label={Text("IP do computador")},singleLine=true,modifier=Modifier.fillMaxWidth())
                        OutlinedTextField(port,{port=it},label={Text("Porta")},keyboardOptions=KeyboardOptions(keyboardType=KeyboardType.Number),singleLine=true,modifier=Modifier.fillMaxWidth())
                        OutlinedTextField(code,{code=it},label={Text("Chave de conexão (64 caracteres)")},modifier=Modifier.fillMaxWidth(),maxLines=3)
                        Button(onClick={
                            try {
                                val p=port.toInt(); require(p in 1..65535 && host.isNotBlank()) { "Confira o endereço e a porta" }
                                Protocol.token(code)
                                prefs.edit().putString("host",host.trim()).putString("port",port).apply()
                                startActivity(Intent(this@MainActivity,PadActivity::class.java).putExtra("host",host.trim()).putExtra("port",p).putExtra("code",code))
                                message=""
                            } catch(e: Exception) { message=e.message ?: "Dados inválidos" }
                        },modifier=Modifier.fillMaxWidth()) { Text("Conectar e jogar") }
                        if(message.isNotEmpty()) Text(message,color=MaterialTheme.colorScheme.error)
                        Text("USB: execute adb reverse tcp:47620 tcp:47620 no PC e use 127.0.0.1 como IP.")
                        HorizontalDivider()
                        Text("Volume + / −: LB / RB. A tecla lateral desliga a tela e encerra o modo controle. O botão Sair sempre permanece disponível.")
                        Text("O modo imersivo não impede totalmente os gestos do sistema nesta versão.",style=MaterialTheme.typography.bodySmall)
                    }
                }
            }
        }
    }
}
