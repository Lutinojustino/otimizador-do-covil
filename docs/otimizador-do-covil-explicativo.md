# Otimizador do Covil — documento explicativo

*Versão do app na data deste documento: v1.6.12 (22/12/2026).*

## O que é

Um otimizador de Windows feito para o PC da live do Lutino Mago Caótico,
em Rust nativo: janela própria do Windows, sem navegador, sem Electron,
sem dependências. O executável tem menos de 1 MB — seria ironia o
otimizador ser o programa mais pesado do PC.

Ele existe porque os otimizadores comuns prometem milagre, instalam
driver errado e mexem no que não devem. Este faz o contrário:

- **Nada de FPS milagroso.** Ele não promete o que não pode entregar.
- **Nada de desativar antivírus ou firewall.** Nunca.
- **Nada de "limpar registro" genérico.** Só ajuste com efeito conhecido.
- **Tudo reversível**, com ponto de restauração criado ao abrir.
- **Driver só oficial e conferido** (ver a seção de rede).
- **Ele diz o que não sabe.** Sensor que o Windows não expõe, ele avisa
  que não expõe — sem inventar número.

## Proteção ao abrir

Assim que abre, antes de liberar qualquer botão, o app cria um **ponto
de restauração** do Windows (ou reaproveita um das últimas 24 horas, que
é o limite do próprio Windows). Os botões ficam travados até terminar.
Ação que exige administrador pede o UAC na hora, em vez de devolver
"acesso negado".

## Diagnóstico e nota de saúde

O topo da janela mostra o estado do PC: processador e uso, placa de
vídeo, memória livre, disco do Windows, temporários, tempo ligado, Modo
de Jogo, transparência, plano de energia e quantos programas abrem junto
com o Windows.

Ele também avisa, com ⚠, o que precisa de atenção:

- disco com menos de 15% livre;
- **driver de rede desatualizado** (genérico da Microsoft ou com mais
  de 2 anos), dizendo onde clicar para atualizar;
- **driver de vídeo antigo**;
- **programas com atualização disponível**, com a contagem.

A **nota de saúde (0–100)**, na aba Monitor, mostra os motivos de cada
desconto — nada de número misterioso.

## As abas

### Otimizar

- **Modo Live** (reversível, com botão de reverter): plano de energia de
  alto desempenho, Modo de Jogo ligado, transparência desligada e cache
  de DNS limpo — o pacote para abrir a live.
- **Limpeza segura**: temporários com mais de 1 dia (arquivo em uso é
  ignorado), Lixeira só com confirmação.
- **Desempenho um por um**: energia, Modo de Jogo, transparência e
  efeitos visuais, sempre com o caminho de volta ao lado.
- **Rede básica**: limpar cache de DNS e testar ping.
- **Manutenção oficial**: ponto de restauração, verificar arquivos do
  Windows (SFC), Windows Update e otimizar unidades — tudo pelas
  ferramentas do próprio Windows.

### Sistema e extras

- **Otimização completa segura** em um clique (só o que é reversível).
- Desligar gravação em segundo plano (Game DVR), aceleração do mouse
  (mira 1:1), Widgets/Copilot da barra de tarefas e telemetria/sugestões
  (sem tocar no Defender nem em atualização de segurança).
- Ligar HAGS (agendamento de GPU).
- Info completa do PC, saúde do disco, processos que mais pesam.
- **Rede avançada**: diagnóstico de rede, otimizar rede, restaurar rede,
  atualizar driver de rede e troca de DNS (Cloudflare/automático).

### Monitor

CPU, RAM, disco e placa de vídeo (uso 3D e VRAM) em tempo real,
processos rodando, nota de saúde com recomendações, **benchmark rápido**
de CPU/memória/disco para comparar antes e depois, análise de limpeza
por categoria com tamanhos, limpeza profunda e exportar relatório.

### Inicialização

Lista os programas que abrem junto com o Windows, com o estado de cada
um. Clique duplo liga/desliga pelo mecanismo oficial do Windows
(StartupApproved), sem apagar nada — dá para reativar na mesma lista.

Ele enxerga até o que o Gerenciador de Tarefas não mostra:

- item escondido nas **contas de serviço do Windows** (HKU), como o
  OneDriveSetup que aparecia duas vezes;
- item que é **atalho na pasta Inicializar** — desligar move o atalho
  para uma pasta de reserva, sem apagar.

### Desinstalar

Lista os programas instalados com tamanho medido de verdade na pasta.
Botão **Maiores primeiro** ordena do maior para o menor — atenção:
Steam e Ubisoft Connect mostram a biblioteca inteira, e o jogo dentro
dela aparece de novo na lista, então somar os dois conta o disco duas
vezes.

Ao desinstalar por aqui, o app roda o desinstalador oficial do programa,
espera terminar e procura o que sobrou: pasta, registro, atalho e
inicialização. **Resíduo** é o que ele tem certeza que é resto de
programa removido. **Órfã** é pasta sem dono, provavelmente lixo — ela
só sai no botão "Limpar tudo, incl. órfãs", depois de você conferir.
Item que não é resíduo pode ser marcado para ignorar.

### Debloat e drivers

- **Remover bloat seguro**: lista fechada de apps de fábrica (Notícias,
  Clima, Clipchamp, Teams pessoal, Copilot, Solitaire e joguinhos).
  Xbox, Game Bar, Loja, Terminal, Fotos e Calculadora ficam. Tudo pode
  voltar pela Microsoft Store.
- **Remover Microsoft Edge**: botão separado, com confirmação própria e
  trava para ele não voltar sozinho. O WebView2 (usado por outros
  programas) fica.
- **Drivers e atualizações**: ver drivers (marca ⚠ DESATUALIZADO),
  atualizar driver de rede, atualizações de apps, atualizar todos os
  apps e buscar Windows Update.
- **Temperaturas**: mede o que o Windows expõe e diz o que ele não expõe.

## Rede e driver: como ele atualiza sem errar

Programa que promete "atualizar todos os drivers" costuma instalar o
errado. Aqui o caminho é outro, e foi testado no PC do Covil em
22/12/2026 (driver de rede saiu de um genérico de 2015 para o oficial
mais novo, sem reiniciar a máquina):

1. O app **analisa a máquina**: placa-mãe, versão do Windows e driver
   de rede instalado.
2. Em placa **ASUS**, consulta a **API oficial da ASUS pelo modelo
   exato** da placa e pelo Windows (10 ou 11), acha o driver de rede
   mais novo e compara com o instalado. Se já estiver no mais novo,
   ele diz "nada a fazer" e para.
3. **Baixa o pacote direto** do servidor oficial do fabricante — sem
   abrir site, sem captcha.
4. Confere o **SHA-256** publicado pelo fabricante. Se não bater,
   aborta sem instalar.
5. Cria ponto de restauração, **exporta o driver atual** como reserva
   e instala pelo pnputil (só entra se casar com o hardware). Se o
   driver ativo não trocar, tenta o instalador do próprio pacote, só
   com assinatura digital válida do fabricante, e reinicia o adaptador.
6. Retesta link e ping e mostra o resultado no registro.

Placa de outra marca: usa instalador já baixado nos Downloads (com
assinatura conferida) ou abre a página oficial do fabricante.

**Otimizar rede** é outra coisa: não instala nada. Ele faz backup dos
ajustes atuais, aplica só o que tem efeito comprovado (economia de
energia da placa desligada, LSO desligado, RSS ligado, autotuning
normal, DNS só se medir melhor), retesta e **reverte sozinho se
piorar**. O botão Restaurar rede volta ao backup. Não rode durante
live ou partida: a conexão cai por alguns segundos.

## Atualização de programas (winget)

Quem atualiza os aplicativos é o **winget**, o gerenciador oficial da
Microsoft que vem com o Windows. Cada pacote vem da fonte oficial do
próprio programa, com hash conferido, na arquitetura certa da máquina.
Ele atualiza **só aplicativo, nunca driver** — driver só pelo caminho
da seção anterior. Se algum programa falhar, os outros continuam e o
registro mostra qual ficou para trás.

## O que ele não faz

- Não promete FPS, não promete ping menor de rota da operadora.
  Ping de rota é da operadora; o app cuida da parte da máquina.
- Não desativa antivírus, firewall nem atualização de segurança.
- Não apaga arquivo seu sem confirmação. Limpeza é temporário, Lixeira
  confirmada e resíduo de desinstalação conferido.
- Não instala driver genérico nem de fonte duvidosa.

## Guia de uso, passo a passo

### Primeira vez: a ordem certa

Não saia clicando em tudo. A ordem que resolve sem criar problema:

1. **Abra o app e espere.** Ele cria o ponto de restauração primeiro e
   trava os botões até terminar. Se o Windows pedir permissão (UAC),
   aceite — é para a proteção funcionar.
2. **Leia o diagnóstico no topo.** Os avisos ⚠ dizem o que atacar
   primeiro. Anote: disco, driver, inicialização, atualizações.
3. **Atualize o driver de rede**, se ele estiver marcado como
   desatualizado: aba **Debloat e drivers > Atualizar driver de rede**,
   confirme e deixe o ciclo terminar sozinho (ele busca, baixa,
   confere, instala e retesta). A conexão cai por alguns segundos —
   nunca faça isso durante live ou partida.
4. **Otimize a rede** depois do driver: **Sistema e extras > Rede
   avançada > Otimizar rede**. Se ele disser "nenhum ajuste
   necessário", ótimo: sua rede já estava certa.
5. **Limpe a inicialização**: aba **Inicialização**, clique duplo no
   que não precisa abrir junto com o Windows (Teams, Spotify, OneDrive
   e afins). Mantenha o que você usa todo dia e o que é do sistema
   (segurança do Windows, antivírus de jogo, ferramenta sua de print).
   Vale no próximo login, e dá para religar na mesma lista.
6. **Atualize os programas**: **Debloat e drivers > Atualizações de
   apps** para ver a lista primeiro; depois **Atualizar todos os
   apps**. Feche os programas abertos que ele pedir e aceite os UAC
   que aparecerem no meio.
7. **Disco cheio**: aba **Desinstalar > Maiores primeiro**. Lembre que
   Steam/Ubisoft contam a biblioteca inteira e o jogo aparece de novo
   na lista — não some os dois. Desinstale por essa aba, um por um, e
   limpe os resíduos quando ele mostrar. Órfã só no botão "Limpar
   tudo, incl. órfãs", depois de conferir o caminho.
8. **Reinicie o PC** no fim da faxina. Inicialização nova e driver novo
   se assentam no boot.

### No dia a dia

- **Antes da live**: aba **Otimizar > Aplicar Modo Live**. Depois da
  live, **Reverter Modo Live** para o PC voltar ao normal.
- **Uma vez por semana**: abra o app, leia os ⚠ do diagnóstico e
  resolva só o que apareceu. Não precisa rodar tudo de novo.
- **PC lento do nada**: aba **Monitor** para ver CPU/RAM/GPU em tempo
  real e **Processos que mais pesam** em Sistema e extras, antes de
  sair desinstalando coisa.
- **Antes/depois de qualquer mudança grande**: rode o **Benchmark
  rápido** na aba Monitor e compare os números, em vez de confiar na
  sensação.

### Erros comuns de quem usa otimizador

- **Clicar em tudo de uma vez.** Faça um passo, leia o registro no
  rodapé, confirme que deu certo, aí vá para o próximo.
- **Mexer durante live ou partida.** Driver, otimizar rede e
  atualização derrubam a conexão por segundos.
- **Desligar o que não reconhece.** Na inicialização e no debloat, só
  desligue o que você sabe o que é. Na dúvida, deixe ligado e pesquise
  o nome — o app mostra o caminho do programa ao selecionar.
- **Somar Steam + jogos** e achar que o disco tem o dobro do tamanho.
  É contagem dupla, explicada na aba Desinstalar.
- **Esperar milagre de ping.** Se o link local está a 1000 Mbps, o
  driver é novo e a perda é zero, o resto é plano e rota da operadora.
  Nenhum botão muda isso — e desconfie de quem promete que muda.
- **Ignorar o registro.** Tudo o que o app faz fica escrito no rodapé,
  com o resultado e o motivo quando algo falha. É ali que você confere
  se funcionou, sem chute.

### Se algo der errado

1. Leia a última linha do registro: ela diz o que falhou e por quê.
2. Rede piorou depois de otimizar: **Sistema e extras > Restaurar
   rede** volta ao backup automático.
3. Driver deu problema: Gerenciador de Dispositivos > adaptador de
   rede > Driver > **Reverter Driver** (o app exporta o driver antigo
   antes de trocar).
4. Programa que você desligou fez falta: religue na aba
   **Inicialização** com clique duplo, ou reinstale pela Microsoft
   Store se foi debloat.
5. Nada disso resolveu: restaure o **ponto de restauração** que o app
   criou ao abrir (Windows > Recuperação > Restauração do Sistema).
