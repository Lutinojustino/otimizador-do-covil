# Otimizador do Covil — Rust nativo (Windows)

> 🚧 **Projeto em construção.** Este repositório guarda a evolução do
> Otimizador do Covil versão a versão, do protótipo em Go à v1.6.20 em Rust.
> A v1.6.20 ainda está em teste no Windows real e não foi aprovada — use por
> sua conta, lendo o que cada botão faz. O histórico completo está no
> [CHANGELOG.md](CHANGELOG.md) e as notas de cada versão em
> [`docs/versoes/`](docs/versoes/). Documentos de apoio:
> [explicativo](docs/otimizador-do-covil-explicativo.md) e
> [guia pós-formatação](docs/guia-pos-formatacao-otimizador-do-covil.md).

Aplicativo **só de otimização do Windows**, com a identidade visual do Covil,
agora em **Rust nativo**: janela própria do Windows, **sem abrir navegador**
e **sem Electron**.

## Por que Rust e não Electron

Electron carrega um Chromium inteiro junto: instalador de 80–150 MB e
centenas de MB de RAM para mostrar botões. Este app é Rust com interface
Win32 direta e **zero dependências externas**: executável de poucos
centenas de KB e consumo mínimo. Para um otimizador, seria ironia o app
ser o programa mais pesado do PC.

Ação que exige administrador (DNS Cloudflare/automático, HAGS, ponto de
restauração manual, limpeza profunda) pede UAC na hora quando o app abriu
sem elevação, em vez de devolver “Acesso negado”.

Limpar resíduo em área do sistema (registro HKLM, Program Files,
ProgramData) pede administrador (UAC) na hora da limpeza, mesmo que o app
tenha aberto sem elevação pelo cache de proteção; o que falhar continua na
lista para tentar de novo, com o motivo no registro.

Janela **redimensionável e maximizável**: o layout acompanha o tamanho,
com mínimo de 920×780. A nota de saúde mostra os motivos com o desconto de
cada um, no registro e na aba Monitor.

## Como usar

1. Baixe o zip da versão mais recente em
   [Releases](https://github.com/Lutinojustino/otimizador-do-covil/releases).
2. Extraia e abra o `OtimizadorDoCovil.exe` — é portátil, não instala nada.
   O zip também traz o código-fonte, as notas da versão e os documentos
   explicativo e de pós-formatação.
3. Se o SmartScreen avisar (app sem assinatura paga):
   **Mais informações → Executar assim mesmo**.

## Proteção automática ao abrir

Assim que o aplicativo abre, antes de liberar qualquer botão de ação, ele
**cria um ponto de restauração** (ou reaproveita um das últimas 24h, que é o
limite do próprio Windows). Os botões ficam travados até isso terminar, para
ninguém clicar em tudo sem proteção.

Criar ponto de restauração exige administrador — então, se o app foi aberto
sem elevação e não há ponto recente, ele **pede a elevação automaticamente**
(UAC) e reabre como administrador para criar o ponto de verdade, sem depender
de clique em botão nenhum. Nas aberturas seguintes dentro de 24h ele sabe que
já está protegido e não pede de novo. Só se você recusar o pedido do Windows
é que ele continua sem proteção, avisando com clareza e pedindo confirmação
extra antes de qualquer ação que mexe no sistema.

## O que faz

- **Diagnóstico**: RAM, disco do Windows, temporários, tempo sem reiniciar,
  Modo de Jogo, transparência, inicialização e plano de energia, com alertas.
- **Modo Live** (reversível): Alto desempenho + Modo de Jogo + transparência
  desligada + DNS limpo, com botão de reverter.
- **Limpeza segura**: temporários com mais de 1 dia (em uso é ignorado),
  Lixeira só com confirmação, atalhos oficiais de armazenamento.
- **Desempenho um por um**: energia, Modo de Jogo, transparência e efeitos
  visuais, sempre com caminho de volta.
- **Rede**: limpar cache de DNS e teste de ping.
- **Rede avançada**: diagnóstico de adaptador/driver/link/ping, otimização
  reversível com backup, restaurar rede e busca/instalação do driver de
  rede certo pelo fabricante (ASUS pela API oficial, com SHA-256 conferido;
  outras marcas por instalador assinado ou página oficial).
- **Manutenção oficial**: ponto de restauração, SFC, Windows Update,
  otimizar unidades.
- **Aba Sistema e extras**: otimização completa segura em um clique,
  desligar gravação em segundo plano (Game DVR), desligar aceleração do
  mouse, ligar HAGS, desligar Widgets/Copilot, info completa do PC
  (GPU/SSD/RAM/placa-mãe), saúde do disco, processos que mais pesam, lista
  da inicialização, Gerenciador de Dispositivos e troca de DNS
  (Cloudflare/automático).
- **Aba Monitor**: CPU, RAM, disco e **placa de vídeo (uso 3D + VRAM usada/total)** em tempo real (barras atualizando a cada
  segundo), processos rodando, tempo sem reiniciar, **nota de saúde do PC
  (0–100) com recomendações** analisada automaticamente ao abrir,
  **benchmark rápido** de CPU/memória/disco para comparar antes/depois,
  **análise de limpeza** por categoria com tamanhos, **limpeza profunda**
  e **exportar relatório** para a Área de Trabalho.
- **Aba Inicialização**: lista dentro do próprio app com estado de cada
  programa, **sem duplicar** quem aparece em várias fontes do Windows
  (uma linha por programa, com as fontes indicadas); desativar/ativar pelo
  mecanismo oficial do Windows (StartupApproved), sem apagar nada, com
  clique duplo para alternar — inclusive atalho da pasta Inicializar e
  item escondido nas contas de serviço (HKU).
- **Aba Desinstalar**: lista de programas instalados com filtro; desinstala
  pelo desinstalador oficial esperando terminar e **procura o resíduo que
  sobrou** (pasta de instalação, pastas em AppData/ProgramData, chaves de
  registro, atalhos e inicialização) para limpar sem deixar rastro.
  **Escanear resíduos** acha resto de desinstalações antigas: entradas de
  desinstalação quebradas, inicialização quebrada, atalhos quebrados e
  pastas órfãs prováveis (marcadas para conferir; só apagam no botão
  específico). Limpeza com trava de caminho: só apaga dentro das áreas
  permitidas.
- **Aba Debloat e drivers**: listar/remover bloatware pré-instalado da lista
  segura, desligar telemetria/sugestões, verificar drivers com problema e
  datas dos principais, **atualizar driver de rede**, atualizações de
  apps pelo winget nos dois escopos (usuário sem elevação e máquina
  elevado, com instalador na tela para quem não aceita modo silencioso),
  busca do Windows Update e **temperaturas/sensores** honestos
  (zona térmica, GPU NVIDIA via nvidia-smi, uso de GPU, temperatura de
  disco; sensor que o Windows não expõe é dito, não inventado).
- **Ícone próprio** do Lutino (mago + gato preto + círculo mágico dourado)
  no executável e na barra de tarefas.

Antes da primeira alteração, o estado anterior é salvo em
`%LOCALAPPDATA%\OtimizadorDoCovil\backup-otimizador.json`.

## O que não faz (de propósito)

Não desativa antivírus/Defender, não apaga arquivo pessoal, não “limpa
registro”, não promete ganho de FPS e não instala nada além dele mesmo.

## Código-fonte e compilação

Fonte completo neste repositório (um único `src/main.rs`, sem crates
externas). Compilar para Windows:

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```
