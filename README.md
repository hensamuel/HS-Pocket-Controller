# HS Pocket Controller — v0.3.0-dev

Aplicativo Android em Kotlin (Compose nas configurações, Canvas no controle), receptor nativo em Rust (egui) e protocolo compartilhado HPC2. Projeto independente da prova de conceito v0.1, sem compatibilidade de rede com HPC1.

## Instalação e pacotes

Consulte [Distribuição](docs/DISTRIBUICAO.md) para instalar pelo gerenciador de pacotes do CachyOS/Arch, gerar AppImage e baixar os artefatos Debian e Android na aba [Actions](https://github.com/hensamuel/HS-Pocket-Controller/actions). Os pacotes são experimentais até a conclusão dos testes.

## 1. Preparar e abrir no Android Studio

Não crie um novo projeto. Extraia este ZIP, abra um terminal na pasta `HPC-0.2.0-dev` e execute:

```fish
python scripts/setup-android.py
```

Este passo obtém a distribuição oficial Gradle 8.11.1, verifica o SHA-256 e gera os arquivos oficiais `gradlew`, `gradlew.bat` e `gradle-wrapper.jar`. O JAR não foi incluído no ZIP porque não havia acesso à distribuição no ambiente de criação. A primeira sincronização também precisa de internet para dependências.

Android Studio → Open → escolha `HPC-0.2.0-dev/android` (a pasta que contém `settings.gradle.kts`). Aguarde Gradle Sync. Em Settings → Build, Execution, Deployment → Build Tools → Gradle, escolha JDK 17 (`/usr/lib/jvm/java-17-openjdk`) ou JDK 21. Use o SDK já instalado em `/home/hs/Android/Sdk`. Se necessário, crie `android/local.properties` com `sdk.dir=/home/hs/Android/Sdk` (não versionar). Selecione o aparelho na barra superior e pressione Run.

Build pelo terminal Fish, sem mudar o Java padrão:

```fish
cd android
env JAVA_HOME=/usr/lib/jvm/java-17-openjdk ./gradlew :app:assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
cd ..
```

Android 9+ (minSdk 28), compileSdk/targetSdk 36, AGP 8.10.1, Kotlin 2.1.21. Não exige NDK, root, Shizuku ou SDK 37. Android 16 tem restrições opcionais de rede local em alguns cenários; se ativadas, a conexão deve ser testada. A tela de controle permanece em paisagem em celulares convencionais.

## 2. Receptor desktop

No CachyOS, abra um terminal na pasta do projeto:

```fish
cd desktop
cargo test --no-default-features
cargo run -- --dry-run
```

Modo diagnóstico: sem injetar comandos. A interface mostra os estados recebidos. Por segurança, o receptor escuta apenas em `127.0.0.1:47620` na primeira execução. A escolha explícita de Wi-Fi ou ADB e do perfil é salva em `receiver.conf`.

Para controle real, confirme que `test -w /dev/uinput` retorna sucesso e execute:

```fish
cargo run --release -- --bind 0.0.0.0:47620
```

Sem GUI: `cargo run --no-default-features -- --cli --dry-run --bind 0.0.0.0:47620`. Use `--bind 127.0.0.1:47620` para USB apenas. Não execute como root. Se o build gráfico reclamar de bibliotecas, confira `wayland libxkbcommon libx11 libxcursor libxrandr libxi libglvnd`.

## 3. Conectar o celular

Abra o receptor e selecione **Ativar Wi-Fi** ou **Somente ADB**. Clique em **Parear celular** e escaneie o QR no Android. O pareamento é salvo; não precisa repetir em cada execução. Para ADB ainda é necessário `adb reverse tcp:47620 tcp:47620`. Para Wi-Fi, confirme a rede local e firewall. A escuta LAN requer ação explícita; não exponha a porta à internet. Se o IP do computador mudar, gere outro QR ou ajuste o endereço nas opções avançadas. O QR contém uma chave de acesso: não compartilhe capturas. A opção de revogar todos os pareamentos gira a chave e desconecta o controle.

## 4. Testar gamepad real

Inicie o receptor sem `--dry-run`, conecte, mova analógicos e pressione os botões de volume. Em outro terminal execute `sudo evtest` e selecione **HS Pocket Controller**. Teste depois no Steam (Configurações → Controle) e em um jogo com suporte a gamepad. A criação uinput é independente do X11/Wayland, mas reconhecimento por Steam/SDL e jogos precisa de validação; não promete XInput em Linux. Desligue a tela ou derrube a conexão enquanto segura um botão: o receptor deve neutralizar em até aproximadamente 350 ms mais agendamento do sistema.

## Perfis e compatibilidade (Linux)
No receptor, selecione **HS Pocket Controller** ou **Compatibilidade Xbox 360**. Também é possível usar `cargo run --release -- --profile xbox360`. O perfil Xbox reproduz VID/PID e códigos do xpad, mas não implementa USB físico, HID ou XInput no Linux. SDL2/SDL3 e Steam devem ser testados; o perfil nativo mantém os identificadores e códigos anteriores. O diagnóstico do receptor verifica uinput, nós evdev legíveis e classificação udev. A troca recria o dispositivo e pode exigir reiniciar o jogo.

Sober: além da permissão de entrada do Flatpak, confira `allow_gamepad_permission: true` no JSON em `~/.var/app/org.vinegarhq.Sober/config/sober/config.json` (documentação: https://vinegarhq.org/Sober/Configuration/index.html). Não é necessário conceder acesso a todos os dispositivos para o teste.

## Câmera (v0.3.0-dev)
No Android, abra **Configurar câmera** antes de conectar. Analógico linear mantém o comportamento anterior; personalizado ajusta ganho, zona morta e curva sem suavização temporal. Mouse relativo substitui o analógico direito por uma área de arraste e gera eventos REL_X/REL_Y em um mouse uinput separado no Linux. Não envia cliques nem movimento ao tocar sem arrastar. Ajustes persistem no celular. O mouse pode mover o cursor no desktop: use em jogos com captura de mouse. Jogos que não aceitam gamepad e mouse simultaneamente podem exigir o modo analógico. Mouse relativo requer receptor atualizado, Linux e acesso a uinput; Windows continua com gamepad experimental. O protocolo mantém os quadros HPC2 de 16 bytes; o bit 15 marca deslocamento relativo único nos campos RX/RY. Clientes anteriores continuam válidos no receptor atualizado. Não use mouse relativo em receptor antigo.

## Limitações e próximos passos

- Modo imersivo esconde as barras, mas o Android pode revelá-las temporariamente. O botão lateral não é interceptado: ele apaga/bloqueia a tela e `onPause` ou o evento de tela desligada encerra a atividade. O comportamento exato na One UI deve ser testado. O app não provisiona modo quiosque nem altera políticas do aparelho.
- Wi-Fi e USB via ADB usam TCP com AES-GCM, chave persistente, QR e reconexão automática. Ainda não há mDNS, UDP, Bluetooth, giroscópio, vibração, editor de layout ou perfis personalizados. O QR concede acesso até revogação; não há chaves individuais por celular. Android guarda a chave em preferências privadas (backup desabilitado); migração para Keystore pendente.
- Linux tem backend uinput. Windows inclui backend XInput experimental via ViGEmBus, um driver legado descontinuado; não foi compilado ou testado e exige driver já instalado. Use `cargo run -- --dry-run` para teste sem driver. O backend futuro não deverá depender exclusivamente desse driver. Teclado/mouse também ficam para próxima versão. Nenhum driver é instalado automaticamente.
- A GUI é inicial, não possui bandeja nem inicialização automática. Um celular por vez.
- O usuário compilou e testou a v0.2.0-dev (analógicos e protocolo funcionais; timeout reproduzido). O usuário confirmou pareamento, eventos evdev/Firefox e funcionamento no Sober (após liberar gamepad nas configurações internas) na v0.2.1-dev. A v0.3.0-dev precisa de novos builds e testes em jogos; não há binários pré-compilados. Consulte `docs/VALIDACAO.md` para testes efetivamente feitos.

## Estrutura

`android/` projeto Android Studio · `desktop/` receptor Rust · `scripts/` preparação e testes · `tests/` vetores e integração · `docs/` protocolo e validação. Idioma principal pt-BR.

## Referências técnicas

- https://developer.android.com/build/releases/agp-8-10-0-release-notes
- https://gradle.org/release-checksums/
- https://docs.rs/evdev/0.13.2/evdev/uinput/
- https://docs.rs/eframe/0.31.1/eframe/

## Licença

O código próprio do HS Pocket Controller é disponibilizado sob [The Unlicense](LICENSE), com dedicação ao domínio público. As dependências e componentes de terceiros permanecem sujeitos às suas respectivas licenças.
