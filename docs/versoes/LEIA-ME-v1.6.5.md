# Otimizador do Covil v1.6.5 — Rede dentro do Otimizador

A otimização de rede entrou no Otimizador do Covil, na aba
"Sistema e extras", grupo "Rede avançada" (ao lado do DNS):

- **Diagnóstico de rede** — adaptador, link negociado (Mbps), driver e
  idade dele, IP/gateway/DNS, MTU, erros de pacote, propriedades
  avançadas e ping/perda para o roteador e para a Cloudflare.
  Só lê, não altera nada.
- **Otimizar rede** — backup antes
  (`%LOCALAPPDATA%\OtimizadorDoCovil\rede-backup.json`), depois só o
  que estiver errado: economia de energia da placa desligada, jumbo
  frame e Large Send Offload desligados, duplex em automático, flow
  control e interrupt moderation desligados, RSS/QoS ligados,
  autotuning TCP em Normal. Retesta link e ping no fim. Pede
  administrador e confirmação; a conexão pode cair por alguns
  segundos — não rode durante live ou partida.
- **Restaurar rede** — volta tudo para os valores do backup.
- **Driver de rede: buscar** — compara o driver instalado com o
  oficial atual da Realtek (lê a página oficial). Se estiver
  desatualizado e o instalador já estiver nos Downloads (últimas
  6h), confere a assinatura digital (precisa ser Realtek válida),
  cria ponto de restauração, exporta o driver antigo e instala,
  retestando no fim. Se o instalador não estiver baixado, abre a
  página oficial na linha certa
  (Win10/Win11 NDIS - Not Support Power Saving) — o download tem
  captcha, então esse clique é seu; baixe e clique no botão de novo.

Nada de tweak de registro genérico, nada de desativar firewall ou
antivírus. Ping de rota da operadora/servidor do jogo não se corrige
com ajuste local — o diagnóstico separa o que é local do que é rota.

## Teste

1. Abrir a v1.6.5 (título confere a versão), aba "Sistema e extras".
2. "Diagnóstico de rede": link, driver e ping no registro.
3. "Driver de rede: buscar": com o driver de 2015, ele abre a página
   da Realtek; baixe a linha Not Support Power Saving e clique de
   novo para instalar com assinatura conferida.
4. "Otimizar rede", confirmar, aceitar o UAC; conferir as alterações
   e o ping depois. "Restaurar rede" desfaz.
