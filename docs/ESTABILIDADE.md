# v0.2.1-dev — estabilidade
- TCP HPC2 preservado. Heartbeat na thread de rede a cada 20 ms quando não há transições.
- Watchdog Android fecha socket bloqueado após 2 s; reconexão com backoff de 0,5 a 2,5 s. Sair, apagar tela ou sair da Activity cancela a reconexão.
- Rust libera entradas após 350 ms sem pacote autenticado; mantém conexão por até 5 s, preservando frames parciais. Após pausa, exige estado neutro para retomar.
- Diagnóstico exibe intervalo entre pacotes, não RTT; log Android: adb logcat -s HPC; receptor: stderr.
- Causa inicial do timeout ainda não comprovada; testar Wi-Fi direto e ADB por pelo menos 10 min cada, com e sem movimento, e derrubar rede enquanto segura botão.
- Testar reconexão, desligamento de tela, perda de foco, saída e liberação pelo evtest. Builds e testes reais pendentes.
