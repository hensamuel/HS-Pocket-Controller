# Câmera — v0.3.0-dev

Modos configurados no celular, antes de abrir o controle:
- Linear: posição proporcional ao deslocamento, sem interpolação temporal. A velocidade/curva final pode depender do jogo.
- Personalizado: ganho 0,5–3, zona morta radial 0–35%, expoente 0,5–2,5. Abaixo de 1 aumenta resposta perto do centro, acima de 1 reduz.
- Mouse relativo (Linux): deslocamento do dedo na área direita, ganho 0,25–4, inversão Y opcional. Não usa o analógico direito. Toque inicial não move o cursor; levantar o dedo não retorna o cursor à origem. Não implementa cliques, giroscópio ou teclado.
- O jogo pode não aceitar entradas mistas ou aplicar aceleração própria. O mouse virtual é um dispositivo separado, sem dependência de X11/Wayland. Windows mantém apenas gamepad.

## Extensão HPC2
Quadro autenticado de 16 bytes inalterado. Bit 15 do campo buttons indica evento relativo; os campos RX/RY são reinterpretados como dx/dy i16, limitado a ±32767. O receptor remove o bit, zera RX/RY e aplica estado gamepad e movimento uma única vez. Outros bits reservados continuam inválidos. Heartbeats contêm apenas estado gamepad; não repetem deslocamentos. Fila serializada preserva transições de botões/gatilhos e soma deltas adjacentes compatíveis; estouro ou atraso causa desconexão/neutralização. O fail-safe descarta movimento até receber estado neutro. Sem timestamp de rede, não há garantia contra todo atraso TCP.

## Testes
- Teste Kotlin puro: CameraQueueTest.kt (curvas, frações, fila, codificação).
- Rust: decode_frame valida marcador, sinal, limites e neutralidade.
- Testar no desktop: receptor sem dry-run, observar cursor ao arrastar, parar ao soltar. Confirmar que os botões e analógico esquerdo continuam ativos, que modo linear não move cursor, e que a troca de modo persiste.
- Testar Roblox/Sober e Steam com jogo que aceite gamepad + mouse; comparar sensação, sensibilidade e inversão. Mouse relativo não é garantido em todos os jogos.
- Sober já foi validado pelo usuário com perfil nativo v0.2.1-dev após habilitar a configuração interna de gamepad.
