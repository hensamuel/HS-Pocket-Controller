# Distribuição — v0.3.0-dev

Os pacotes são experimentais e devem ser validados antes da publicação estável.
No CachyOS/Arch, a partir do clone:
```sh
cd packaging/arch
makepkg -si
```
O pacote instala o aplicativo no menu, ícone, regra udev para a sessão local ativa e carregamento do módulo uinput no boot. Não abre firewall, não configura autostart, não executa o receptor como root e não modifica as chaves de pareamento. Se a ACL ainda não aparecer, encerre e reabra a sessão local ou reinicie. Verifique com `test -w /dev/uinput`.

Debian/Mint/Ubuntu: instale o .deb com `sudo apt install ./arquivo.deb`. A base de compilação do pacote CI é Ubuntu 22.04 (glibc 2.35); versões mais antigas não são suportadas.

AppImage: torne executável e abra. Utiliza bibliotecas gráficas do sistema e não instala regras privilegiadas. Caso ainda não tenha acesso a uinput, configure-o explicitamente como administrador: a partir do clone, execute `sudo install -Dm644 packaging/linux/70-hs-pocket-controller.rules /etc/udev/rules.d/70-hs-pocket-controller.rules`, `sudo modprobe uinput`, `sudo udevadm control --reload-rules` e `sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput`. Não use chmod 666. AppImage não inclui integração automática com menu.

Android: o CI gera APK de teste (debug). Não é compatível para atualizar uma instalação assinada por outra chave; não desinstale sem considerar perda das preferências. Para distribuição oficial, configure no GitHub Actions os secrets HPC_KEYSTORE_BASE64, HPC_KEYSTORE_PASSWORD, HPC_KEY_ALIAS e HPC_KEY_PASSWORD. Guarde a chave fora do repositório e faça backup. Sem esses secrets, não publique APK como release oficial. O versionCode deve aumentar nas futuras versões.

A execução do workflow gera artefatos para download na aba Actions. O instalador Windows permanece pendente de validação do backend ViGEmBus. Nenhum pacote instala drivers Windows.
