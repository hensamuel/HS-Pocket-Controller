# Diretrizes HPC
- Português brasileiro como idioma principal de interface e documentação.
- Android Kotlin/Compose/Canvas; desktop Rust/egui. Não exigir root ou ADB para Wi-Fi.
- Nunca publicar chaves de pareamento ou ampliar escuta de rede por padrão. Não instalar drivers automaticamente.
- Priorize liberação de entradas ao desconectar, apagar tela ou perder sessão. Mantenha protocolo documentado e testes cruzados.
- Não declarar compilação, latência ou compatibilidade sem teste real. Use Android CLI disponível no ambiente para inspeção e validação (consulte skill android-cli local).
- Não alterar políticas de proprietário do aparelho ou tornar o modo quiosque obrigatório. Mantenha saída de emergência e acesso à interface original.
- Antes de evoluir recursos: validar build, USB, Wi-Fi e uinput no CachyOS. Windows é experimental e precisa de teste próprio.
