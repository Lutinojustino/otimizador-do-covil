# Acabei de formatar o computador — o que fazer com o Otimizador do Covil

Guia passo a passo para deixar o Windows recém-formatado pronto para
jogar e fazer live, na ordem certa. Siga na sequência: cada passo
depende do anterior, e pular etapa é o que faz driver entrar errado e
programa brigar com atualização.

Tempo total estimado: 40 a 90 minutos, a maior parte esperando
download e reinício. Não faça com live marcada para daqui a pouco.

---

## Antes do Otimizador: o Windows primeiro

O Otimizador cuida do ajuste fino. A base quem instala é o Windows e
os fabricantes — nessa ordem:

1. **Conecte no cabo de rede**, se puder. Wi-Fi funciona, mas cabo é
   mais rápido e estável para baixar tudo o que vem a seguir.
2. **Windows Update até zerar**: Configurações > Windows Update >
   Verificar atualizações. Instale, reinicie se pedir, e repita até
   ele dizer que está atualizado. Isso já traz driver básico de rede,
   som e vídeo funcionando.
3. **Driver da placa de vídeo** pelo site oficial (AMD, NVIDIA ou
   Intel, conforme sua GPU). É o driver que mais pesa em jogo e o
   Windows Update costuma trazer uma versão antiga.
4. **Driver do chipset** pelo site da fabricante da placa-mãe (ASUS,
   MSI, Gigabyte...), procurando pelo modelo exato da sua placa.
5. **Reinicie** depois dos drivers, mesmo se ninguém pedir.

Não instale "pacote de drivers" nem programa que promete atualizar
tudo. Driver certo é o do fabricante, para o modelo exato — é
exatamente o critério que o Otimizador usa na parte dele.

## Passo 1 — Abrir o Otimizador e deixar ele proteger

1. Abra o `OtimizadorDoCovil.exe` (ou o instalado). Se o SmartScreen
   avisar: **Mais informações > Executar assim mesmo**.
2. Espere a proteção terminar: ele cria um **ponto de restauração**
   antes de liberar os botões. Aceite o pedido de permissão (UAC).
3. Leia o **diagnóstico no topo** e os avisos ⚠. Num Windows recém-
   formatado é normal aparecer driver de rede genérico e programa com
   atualização — é isso que os próximos passos resolvem.

## Passo 2 — Driver de rede oficial, automático

1. Aba **Debloat e drivers > Atualizar driver de rede**.
2. Confirme e aceite o UAC. Ele analisa a máquina (placa-mãe, Windows,
   driver atual), consulta o fabricante pelo modelo exato, baixa o
   pacote oficial, confere o SHA-256, guarda o driver atual como
   reserva, instala e retesta o ping. Você não abre site nenhum.
3. Leia o registro no rodapé: tem que terminar com a versão nova do
   driver e ping sem perda. Se disser "já está na versão mais nova",
   o Windows Update já tinha trazido o certo — siga em frente.

A conexão cai por alguns segundos na troca. Normal.

## Passo 3 — Otimizar a rede

1. **Sistema e extras > Rede avançada > Otimizar rede**.
2. Ele faz backup, aplica só ajuste com efeito comprovado, retesta e
   reverte sozinho se piorar. "Nenhum ajuste necessário" também é
   resultado bom: significa que já estava certo.
3. Opcional: **DNS Cloudflare (1.1.1.1)** no mesmo grupo, se você quer
   o DNS da Cloudflare em vez do da operadora. Dá para voltar com
   **DNS automático** quando quiser.

## Passo 4 — Tirar o bloat de fábrica

Windows novo vem com app que ninguém pediu. Aba **Debloat e drivers**:

1. **Listar bloat instalado** para ver o que tem.
2. **Remover bloat seguro**: sai Notícias, Clima, Clipchamp, Teams
   pessoal, Copilot, Solitaire e joguinhos. Xbox, Game Bar, Loja,
   Terminal, Fotos e Calculadora ficam. Tudo volta pela Microsoft
   Store se um dia fizer falta.
3. **Remover Microsoft Edge** só se você usa outro navegador e quer
   ele fora de verdade. Botão separado, com confirmação própria; o
   WebView2 que outros programas usam fica.

## Passo 5 — Instalar seus programas e já atualizar

1. Instale o que você usa (navegador, Discord, OBS, Steam, jogos...)
   pelos sites oficiais ou pela Microsoft Store.
2. Volte ao Otimizador: **Debloat e drivers > Atualizações de apps**
   para ver a lista, depois **Atualizar todos os apps**. Quem atualiza
   é o winget, da Microsoft, com pacote oficial e hash conferido —
   só aplicativo, nunca driver.
3. Feche os programas que ele pedir e aceite os UAC no caminho. Se
   algum falhar, o registro diz qual; os outros continuam.

## Passo 6 — Limpar a inicialização

Programa recém-instalado adora abrir junto com o Windows sem pedir.

1. Aba **Inicialização**.
2. Clique duplo para desligar o que não precisa abrir junto: Teams,
   Spotify, OneDrive, atualizadores e afins. O app enxerga até item
   escondido que o Gerenciador de Tarefas não mostra.
3. Mantenha: segurança do Windows, antivírus de jogo (ex.: Riot
   Vanguard), e ferramenta sua que você quer sempre aberta.
4. Só desligue o que você reconhece. Na dúvida, selecione o item e
   veja o caminho do programa antes de decidir.
5. Vale no próximo login. Religar é clique duplo na mesma lista.

## Passo 7 — Ajustes de jogo e live

Na aba **Sistema e extras**, um por um, lendo o registro a cada um:

- **Desligar gravação em 2º plano** (Game DVR): para o Windows não
  gravar seu jogo por trás sem você pedir.
- **Desligar aceleração do mouse**: mira 1:1, do jeito que jogo de
  tiro pede. Vale por completo ao sair e entrar no Windows.
- **Ligar HAGS (GPU)**: agendamento de GPU por hardware; vale depois
  de reiniciar. Se algum jogo ficar instável, desligue em
  Configurações > Tela > Gráficos.
- **Desligar Widgets/Copilot** e **telemetria/sugestões**: menos coisa
  chamando atenção e rodando por trás. Não mexe no Defender nem em
  atualização de segurança.
- **Efeitos visuais p/ desempenho** se o PC for fraco; num PC forte,
  transparência desligada já basta (o Modo Live faz isso).

E o principal para o dia a dia: aba **Otimizar > Aplicar Modo Live**
antes de abrir a live (energia em alto desempenho, Modo de Jogo,
transparência desligada, DNS limpo) e **Reverter Modo Live** depois.

## Passo 8 — Conferir o resultado

1. **Atualizar diagnóstico** no topo: os ⚠ de driver e atualização
   têm que ter sumido. Disco e inicialização devem estar limpos num
   Windows novo.
2. Aba **Monitor**: veja a **nota de saúde** e os motivos de cada
   desconto. Rode o **Benchmark rápido** e guarde os números — é sua
   referência para comparar daqui a meses, quando o PC "parecer
   lento".
3. **Testar ping** (aba Otimizar) e um teste de velocidade no
   navegador. Se a velocidade ficar muito abaixo do plano contratado
   com link local a 1000 Mbps e driver novo, o problema é plano/rota
   da operadora — nenhum otimizador passa por cima disso, e agora
   você tem os números para cobrar.
4. **Reinicie** uma última vez e confira se tudo abre como você deixou:
   inicialização limpa, driver certo, programas atualizados.

## O que não fazer num Windows recém-formatado

- **Não instale "atualizador de drivers"** de terceiro. É a forma mais
  rápida de quebrar um Windows limpo.
- **Não desative antivírus nem firewall** "para ganhar FPS". Não ganha,
  e o risco é real.
- **Não rode "limpador de registro"**. Registro não é sujeira; apagar
  chave no escuro cria problema que só aparece semanas depois.
- **Não clique em tudo de uma vez** no Otimizador. Um passo, leia o
  registro, confirme, próximo passo.
- **Não formate de novo por lentidão** sem antes olhar a aba Monitor e
  os processos que mais pesam. Quase sempre é um programa, não o
  Windows.

## Resumo de bolso

Windows Update até zerar → GPU e chipset do fabricante → reiniciar →
Otimizador: proteção → driver de rede → otimizar rede → debloat →
instalar programas → atualizar apps → limpar inicialização → ajustes
de jogo → diagnóstico e benchmark → reiniciar. Pronto para a live.
