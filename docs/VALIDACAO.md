# Validação v0.2.0-dev

Executados no ambiente de criação:
- `scripts/teste-kotlin.sh`: compilação JVM de Protocol.kt e Connection.kt, 5 verificações de chave, serialização, criptografia e rejeição de nonce incorreto. Passou.
- `python tests/test_integration.py`: cliente Kotlin real contra servidor de referência Python independente usando socket TCP, HMAC-SHA256 e AES-GCM. Passou (9 pacotes observados, incluindo pressionar, soltar e heartbeat).
- Vetores de referência incorporados aos testes Rust. Não executados aqui.

Não executados: build Gradle/APK, build e testes Cargo, sincronização Android Studio, teste na One UI, criação uinput, Steam/jogos, ViGEmBus/Windows e latência real. O ambiente de criação não tem SDK Android, Rust nem acesso aos repositórios de dependências. O bootstrap Gradle está incluído, mas ainda precisa ser executado localmente. Não confundir testes JVM e servidor Python com compilação Android ou validação Rust.

## Critérios de aceite no PC do usuário
1. Gerar wrapper e sincronizar Android Studio; `:app:assembleDebug` com sucesso.
2. `cargo test --no-default-features` e `cargo build --release` com sucesso.
3. Conectar por USB em modo diagnóstico; validar A/B/X/Y, direcional, analógicos e volume.
4. Repetir em Wi-Fi, depois com uinput real. Verificar evtest e Steam/jogo.
5. Segurar botão e desconectar cabo, desligar Wi-Fi, apertar tecla lateral e parar receptor; validar neutralização.
6. Conferir revelação temporária das barras do Android, retorno após desbloqueio, multitoque e ausência de comandos presos.
7. Validar Windows em ambiente próprio antes de qualquer release.
