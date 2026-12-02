# Compatibilidade e latência — v0.2.2-dev

## Perfis Linux
- Nativo: identidade original (1234:5678, versão 0111), códigos posicionais BTN_WEST e BTN_NORTH.
- Xbox 360: identidade de compatibilidade 045e:028e, versão 0114, nome usado pelo xpad; X/Y usam os aliases históricos do driver. Mantém eixos de gatilho e hat. Não é hardware Microsoft, nem oferece vibração ou USB/HID real.
- SDL2/SDL3: a identidade e os códigos Xbox são destinados a aproveitar mapeamentos existentes; o reconhecimento e o GUID efetivo devem ser confirmados por um testador SDL. Não injeta mapeamentos globais.
- Windows: ViGEmBus experimental permanece inalterado.
- Perfil e escuta escolhidos pela GUI persistem no arquivo receiver.conf. Argumentos CLI prevalecem nesta execução. Primeira execução somente localhost.

## Fila Android
Fila limitada a 32 estados. Movimentos consecutivos com os mesmos botões e gatilhos podem ser consolidados; as transições digitais e dos gatilhos permanecem ordenadas. Estados pendentes acima de 150 ms ou estouro da fila interrompem a sessão para reconexão e neutralização. Primeiro estado autenticado enviado é neutro. Não há garantia de latência de 150 ms ponta a ponta: buffers TCP e rede podem reter pacotes já enviados. O fail-safe do receptor permanece em 350 ms.

## Validação proposta
1. cargo test --no-default-features; cargo check; cargo run --release.
2. Android: assembleDebug, adb install -r e scripts/teste-kotlin.sh.
3. Testar Firefox, Steam e jogo com suporte a controle em ambos os perfis; conferir X/Y e gatilhos.
4. Trocar perfil, observar recriação do dispositivo; reiniciar jogo quando necessário.
5. Confirmar persistência do perfil/escuta após fechar receptor e abertura somente localhost em instalação nova.
6. Testar rede instável com pressões rápidas, solturas e movimentação; confirmar ausência de entradas presas e reconexão.
7. Sober: permitir gamepad na configuração interna e acesso Flatpak a input, sem executar como root.

Referências: https://docs.rs/evdev/0.13.2/evdev/uinput/struct.VirtualDeviceBuilder.html ; https://github.com/torvalds/linux/blob/master/drivers/input/joystick/xpad.c ; https://vinegarhq.org/Sober/Configuration/index.html .
