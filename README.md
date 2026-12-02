# HS Pocket Controller — v0.2.0-dev

Aplicativo Android em Kotlin (Compose nas configurações, Canvas no controle), receptor nativo em Rust (egui) e protocolo compartilhado HPC2. Projeto independente da prova de conceito v0.1, sem compatibilidade de rede com HPC1.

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

Modo diagnóstico: sem injetar comandos. A interface mostra os estados recebidos. Por segurança, o receptor escuta apenas em `127.0.0.1:47620` inicialmente.

Para controle real, confirme que `test -w /dev/uinput` retorna sucesso e execute:

```fish
cargo run --release -- --bind 0.0.0.0:47620
```

Sem GUI: `cargo run --no-default-features -- --cli --dry-run --bind 0.0.0.0:47620`. Use `--bind 127.0.0.1:47620` para USB apenas. Não execute como root. Se o build gráfico reclamar de bibliotecas, confira `wayland libxkbcommon libx11 libxcursor libxrandr libxi libglvnd`.

## 3. Conectar o celular

**USB (primeiro teste recomendado):** inicie o receptor com `cargo run -- --dry-run` e execute em outro terminal `adb reverse tcp:47620 tcp:47620`. No app use IP `127.0.0.1`, porta `47620` e a chave exibida no PC. Pode transferir a chave usando a área de transferência via scrcpy, ou digitá-la. Remova o encaminhamento com `adb reverse --remove tcp:47620` após testar. USB sem depuração não está implementado.

**Wi-Fi:** inicie com `--bind 0.0.0.0:47620` (adicione `--dry-run` para diagnóstico). Use o IP LAN do computador e a chave exibida. O IP sugerido pode apontar para outra interface; confira com `ip -br addr`. Celular e PC devem estar na mesma rede. Se o UFW bloquear, permita somente a rede local real, por exemplo `sudo ufw allow from 192.168.1.0/24 to any port 47620 proto tcp comment 'HPC LAN'` (substitua a sub-rede conforme sua rede). Não exponha a porta à internet.

## 4. Testar gamepad real

Inicie o receptor sem `--dry-run`, conecte, mova analógicos e pressione os botões de volume. Em outro terminal execute `sudo evtest` e selecione **HS Pocket Controller**. Teste depois no Steam (Configurações → Controle) e em um jogo com suporte a gamepad. A criação uinput é independente do X11/Wayland, mas reconhecimento por Steam/SDL e jogos precisa de validação; não promete XInput em Linux. Desligue a tela ou derrube a conexão enquanto segura um botão: o receptor deve neutralizar em até aproximadamente 350 ms mais agendamento do sistema.

## Limitações e próximos passos

- Modo imersivo esconde as barras, mas o Android pode revelá-las temporariamente. O botão lateral não é interceptado: ele apaga/bloqueia a tela e `onPause` ou o evento de tela desligada encerra a atividade. O comportamento exato na One UI deve ser testado. O app não provisiona modo quiosque nem altera políticas do aparelho.
- Wi-Fi e USB via ADB usam TCP com AES-GCM e chave aleatória; não há QR, mDNS, UDP, reconexão automática, Bluetooth, giroscópio, vibração, editor ou perfis nesta versão.
- Linux tem backend uinput. Windows inclui backend XInput experimental via ViGEmBus, um driver legado descontinuado; não foi compilado ou testado e exige driver já instalado. Use `cargo run -- --dry-run` para teste sem driver. O backend futuro não deverá depender exclusivamente desse driver. Teclado/mouse também ficam para próxima versão. Nenhum driver é instalado automaticamente.
- A GUI é inicial, não possui bandeja nem inicialização automática. Um celular por vez.
- Não foi possível executar Gradle/Cargo completos no ambiente de criação (sem SDK/Rust e sem rede); não há APK nem binário pré-compilado. Consulte `docs/VALIDACAO.md` para testes efetivamente feitos.

## Estrutura

`android/` projeto Android Studio · `desktop/` receptor Rust · `scripts/` preparação e testes · `tests/` vetores e integração · `docs/` protocolo e validação. Idioma principal pt-BR.

## Referências técnicas

- https://developer.android.com/build/releases/agp-8-10-0-release-notes
- https://gradle.org/release-checksums/
- https://docs.rs/evdev/0.13.2/evdev/uinput/
- https://docs.rs/eframe/0.31.1/eframe/
