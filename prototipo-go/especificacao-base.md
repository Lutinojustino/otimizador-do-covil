# App do Covil — especificação para gerar o aplicativo

> Documento para colar em outra IA (ou usar como base de desenvolvimento) e gerar um app do **Covil do Lutino**.
> Atualizado em 19/12/2026. Não invente dados além do que está aqui; se faltar algo, pergunte ao Lucas.

---

## 1. O que é o app

Um aplicativo do **Covil do Lutino**, a comunidade do streamer **Lutino Mago Caótico** (Lucas).
O app reúne num lugar só: status da live, cortes, Roleta do Caos, serviços do Covil e links das redes.
Tom: gameplay + conversa + resenha, magia roxa, runas e "caos controlado". Humor leve, comunidade acolhedora.
Frase do canal: **"Não prometo ser o melhor jogador. Prometo que vai ser divertido."**

## 2. Identidade visual (obrigatória)

- Fundo escuro, destaques em violeta/magenta, **dourado só nos detalhes**.
- Runas, círculos mágicos e pentagrama como elementos decorativos.
- Textos sempre em **português**.
- Paleta oficial:
  - Preto místico `#080010`
  - Roxo profundo `#200040`
  - Violeta mágico `#A010F0`
  - Magenta elétrico `#E000D5`
  - Dourado quente `#F0A060`
  - Amarelo-ouro `#FFB52E`
  - Lilás claro `#E8CFFF`
  - Branco quente `#FFF4E8`
- O Lutino é um **mago humano**: cabelo castanho espetado, óculos, barba, casaco longo preto com detalhes dourados, pentagrama dourado nas costas, colar de pentagrama, botas pretas. **Nunca** passarinho/calopsita.
- A esposa é a **Player 2** (nunca "Player 1", nome não informado, não aparece nas lives).
- O gato preto é só mascote visual; Lucas não tem gato em casa.
- Nick nos jogos: **SolusUmbra** (diferente do nome do canal).

## 3. Telas do app

### 3.1 Início
- Avatar do Lutino, nome do canal e frase do canal.
- Status da live: **AO VIVO** (com botão para assistir) ou **offline** (com próximo horário previsto, se houver).
- Botões rápidos: Twitch, YouTube, TikTok, Instagram, Discord.
- Último corte publicado em destaque.

### 3.2 Cortes
- Lista dos cortes recentes (YouTube Shorts / TikTok / Reels), com capa, título e link.
- Cada corte tem uma pergunta com lado para escolher (ex.: "MIRA ou CAOS?") — votação simples dentro do app, com resultado em porcentagem.
- Filtro por jogo.

### 3.3 Roleta do Caos
Reproduzir a lógica atual da Roleta:
- **Giro por live** — só jogos de partida: VALORANT, Rainbow Six Siege, Delta Force.
  - Sorteia jogo + desafio, com tipo e nível de caos: ✦ Leve, ✦✦ Caótico, ✦✦✦ Insano.
  - Modo **"Roleta manda"** (solo) é o padrão enquanto o chat tem pouco movimento; **"Chat manda"** só com chat animado.
  - Resultado gera título e descrição prontos para copiar.
  - Regra conhecida: no desafio "sem airdrop", pode lootear o mapa normalmente; só não pode pegar o drop do avião.
- **Modo história — desafio da série**: jogos de história NÃO giram por live. Sorteia uma vez, antes de começar, uma restrição permanente para a série inteira (ex.: sem pote de cura, a não ser que a missão force).
  - Ghost Recon Wildlands: seletor **Sortear o modo / Modo Ghost / Modo normal**, cada um com suas restrições.
  - Cyberpunk 2077: sorteia a rota do V (Nômade / Marginal / Corporativo).
  - Watch_Dogs 1 e 2, Hogwarts Legacy, Call of Juarez: Gunslinger, Vampyr, The Forest.
- **Stardew Valley — meta do save**: 17 metas simples com prazo (ex.: peixes lendários e Dança das Flores no ano 1, Centro Comunitário em 1 ano, 4 velas em 2 anos). **Nada de speedrunner.**
- Graveyard Keeper, Supermarket Simulator e Cash is King: save contínuo, fora do sorteio.

### 3.4 Serviços do Covil
Duas frentes, com peso igual. Preços públicos:

**Clipagem de lives** (a partir de R$ 79,90)
- Start: até 15 cortes / 2h de live — R$ 79,90
- Creator: até 30 cortes / 4h — R$ 139,90
- Pro: até 50 cortes / 6h — R$ 189,90
- Streamer: até 60 cortes / 8h — R$ 249,90 (vagas limitadas)
- Influencer: até 100 cortes / 12h — R$ 399,90 (vagas limitadas)
- Garantia de pelo menos 80% dos cortes em todos os planos.
- Entrega 48h até o Pro, 72h Streamer/Influencer; 1 revisão; Pix 50/50.
- Amostra grátis: 1 corte de teste para streamer novo (1 por canal, até 72h, sem revisão).

**Identidade visual para canais**
- Essencial: R$ 249,90 — entrevista/ficha, 2 direções, paleta, referência do personagem, 1 avatar, 1 banner, tela offline do perfil, 1 rodada de ajuste, até 5 dias úteis.
- Completa: R$ 499,90 de lançamento (primeiros 5 clientes) → R$ 699,90 — tudo do Essencial + adaptação de banner, 3 telas do OBS (starting/BRB/ending), moldura de webcam estática, até 6 painéis, até 4 alertas, até 6 badges, 1 cartão com QR (LivePix ou equivalente), até 10 dias úteis.
- Pix 50/50; prazo conta do Pix de 50% + ficha do canal.
- Moldura de webcam é sempre estática; animada não é oferecida.
- Botão de contato que abre o Discord do Covil.

> Não exibir no app: desconto de parceiro (-20%) nem preço de amigo. Isso é interno.

### 3.5 Comunidade
- Convite do Discord: https://discord.gg/vevsrP2d5H (cargo Viajante automático ao entrar).
- Comandos do bot Familiar do Covil: !ajuda, !live, !pix, !clipagem, !redes, !regras, !fila, !so.
- Regras resumidas do Covil e como entrar na fila para jogar junto.

### 3.6 Redes (links oficiais)
- Twitch: https://www.twitch.tv/lutinojustino
- YouTube: https://www.youtube.com/@LutinoJustino
- TikTok: @lutino.mago.caotico
- Instagram: @lutinojustino
- Discord: https://discord.gg/vevsrP2d5H
- LivePix: livepix.gg/lutinojustino
- eGameArena: @lutinojustino

## 4. Regras de conteúdo

- Lives: padrão de 2h, mínimo de 3 por semana, demais dias bônus — sem prometer horário fixo no app.
- Nunca anunciar live sem o Lucas confirmar o jogo do dia.
- Cortes só entram no app depois de aprovados pelo Lucas.
- Títulos curtos, com humor, modo/desafio e caos do Lutino.
- Não mexer nem citar o Instagram @lutino.poeta.

## 5. Requisitos técnicos sugeridos

- Mobile primeiro (Android), responsivo; tema escuro fixo na paleta do Covil.
- Sem login obrigatório para navegar; login só se houver votação/fila.
- Status da live e cortes podem começar como dados editáveis num arquivo de configuração (JSON), para trocar por API depois (Twitch/YouTube).
- A Roleta precisa funcionar offline, com os desafios embutidos no app.
- Botões de copiar título/descrição na Roleta.
- Acessibilidade: contraste alto nos textos (branco quente sobre preto/roxo), alvos de toque grandes.

## 6. Prompt pronto para colar na IA geradora

"Crie um aplicativo mobile do Covil do Lutino seguindo esta especificação. Use exatamente a paleta e a identidade descritas, textos em português, telas Início, Cortes, Roleta do Caos, Serviços e Comunidade. A Roleta precisa sortear jogo de partida + desafio com nível de caos e gerar título/descrição copiáveis, e ter a seção de modo história com restrição permanente de série. Não invente preços, links ou personagens além dos descritos."
