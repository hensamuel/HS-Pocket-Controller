# HPC2 (experimental)

TCP, big endian, porta padrão 47620. O servidor escuta somente loopback por padrão; o usuário pode habilitar LAN explicitamente. Um cliente por vez. A chave de pareamento é 32 bytes aleatórios, exibidos como 64 caracteres hexadecimais. É persistente no armazenamento privado do receptor e pode ser revogada. O QR exibido sob demanda transporta endereço, porta e chave; quem o possuir pode autenticar até a revogação. Não publicar, nem encaminhar a porta à internet.

1. Servidor envia `HPC2` (4 bytes ASCII) e desafio aleatório de 32 bytes.
2. Cliente envia 32 bytes aleatórios independentes. Ambos concatenam os desafios na ordem servidor, cliente.
3. Derivam chaves separadas por direção: HMAC-SHA256(chave de pareamento, desafios || ASCII `HPC2/client` ou `HPC2/server`).
4. Cliente envia 16 bytes zero cifrados com AES-256-GCM, contador 0 (32 bytes incluindo tag de 16 bytes).
5. Servidor valida e devolve byte `01` cifrado com a chave server, contador 0 (17 bytes incluindo tag).
6. Cliente envia estados completos de 16 bytes cifrados, contador começa em 1. Cada pacote tem 32 bytes. Nonce: 4 bytes zero, contador u64 big endian. Não há AAD; as direções têm chaves diferentes. Recepção fora de ordem, corrupção ou contadores errados encerram a sessão.

Estado: u32 bits, i16 LX, LY, RX, RY (-32767..32767, Y positivo para baixo), i16 LT, RT (0..255). Bits 0..14: A, B, X, Y, LB, RB, Back, Start, Home, L3, R3, cima, baixo, esquerda, direita. A partir da v0.3.0-dev, bit 15 indica movimento de mouse relativo único: RX/RY transportam dx/dy com o mesmo limite; o receptor retira o bit e zera os eixos RX/RY do gamepad. Bits 16..31 continuam reservados e devem ser zero. Heartbeat nunca repete o movimento relativo.

Envio imediato de estados alterados, repetição a cada 20 ms quando ocioso. Fila limitada a 32; estados analógicos adjacentes podem ser consolidados e movimentos relativos adjacentes compatíveis somados. Estouro ou idade acima de 150 ms da fila encerra a sessão e inicia reconexão. Receptor neutraliza após 350 ms sem pacote autenticado e encerra a sessão após 5 s. Leituras parciais são preservadas; após uma pausa exige um estado neutro antes de retomar. Desconexão, erro de autenticação ou pacote inválido também neutralizam. Fechar janela, parar receptor ou finalizar atividade também libera o controle. A latência e o tempo real de neutralização dependem do sistema e precisam de medição.

Construção experimental com primitivas padrão; não auditada, sem sigilo futuro, sem proteção contra DoS em LAN. Não equivale a TLS. Migração para um protocolo padronizado (TLS/Noise) é recomendada antes de distribuição estável.
