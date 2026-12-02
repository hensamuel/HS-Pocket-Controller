# v0.2.1-dev — estabilidade
- TCP HPC2 preservado. Heartbeat na thread de rede a cada 20 ms quando não há transições.
- Watchdog Android fecha socket bloqueado após 2 s; reconexão com backoff de 0,5 a 2,5 s. Sair, apagar tela ou sair da Activity cancela a reconexão.
- Rust libera entradas após 350 ms sem pacote autenticado; mantém conexão por até 5 s, preservando frames parciais. Após pausa, exige estado neutro para retomar.
- Diagnóstico exibe intervalo entre pacotes, não RTT; log Android: adb logcat -s System.err; receptor: stderr.
- Causa inicial do timeout ainda não comprovada; testar Wi-Fi direto e ADB por pelo menos 10 min cada, com e sem movimento, e derrubar rede enquanto segura botão.
- Testar reconexão, desligamento de tela, perda de foco, saída e liberação pelo evtest. Builds e testes reais pendentes.

Pareamento QR local, chave persistente no diretório de configuração do usuário (0600 no Unix), opção para revogar todos. QR precisa ser aberto no PC; não é descoberta mDNS nem aprovação individual. A chave fica em preferências privadas Android, sem backup. Testar câmera, persistência, revogação, chave inválida e reconexão após reiniciar o receptor. O QR deve ser mantido privado.

## Regressões
`cargo test --no-default-features` inclui teste de frame parcial, neutralização e retomada. `python tests/test_reconnect.py` (kotlinc, Java e cryptography) força a queda de TCP, verifica nova autenticação e descarte de estado antigo. Executar também `python tests/test_integration.py`. Teste real no Android e Rust ainda necessário.
