# Otimizador do Covil v1.5.5 — programas zerados na lista

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.5.4.

## O que mudou

A v1.5.4 corrigiu o tamanho zerado só nos detalhes, ao clicar no programa.
Na **lista**, jogo da Steam/Epic e programa sem tamanho no registro
continuavam sem número nenhum. A v1.5.5 fecha isso:

1. Ao abrir a lista, todo programa que veio zerado do Windows é **medido na
   pasta em segundo plano**, um a um, e a linha dele na lista se preenche
   com o tamanho real (ex.: Cyberpunk 2077 · 67,1 GB) sem travar a tela e
   sem perder filtro/seleção. Enquanto mede, a linha diz "medindo tamanho…".
2. **Cache de 7 dias** (`%LOCALAPPDATA%\OtimizadorDoCovil\tamanhos-medidos.txt`):
   nas próximas aberturas a lista já vem completa, sem medir tudo de novo.
   Quem não deu para medir também fica registrado, para não repetir a
   medição a cada abertura.
3. Programa sem pasta de instalação no registro: a pasta para medir é
   derivada do ícone ou do desinstalador (nunca da pasta da Steam/msiexec,
   que são compartilhadas). Essa pasta derivada é **só para medir** — a
   limpeza de resíduos continua usando só a pasta oficial do registro.
4. Se mesmo assim não der para medir, a linha diz "tamanho não informado".
   Nunca "0 MB", nunca em branco fingindo que está tudo certo.

Tudo da v1.5.4 continua: desinstalar sem janela preta, lista travada
durante, sucesso só com entrada fora do registro, Claude fora dos
resíduos, caminho inteiro visível e "Ignorar selecionado".

## Roteiro de teste

1. Abrir (título v1.5.5) e ir na aba Desinstalar: as linhas sem tamanho
   devem ir se preenchendo sozinhas em alguns segundos (Cyberpunk, Delta
   Force, Fortnite…). Nenhuma linha em branco, nenhuma "0 MB".
2. Fechar e abrir de novo: a lista já abre com os tamanhos (cache).
3. Clicar num jogo da Steam: detalhes com tamanho medido e a observação
   de que o Windows não informou.
4. Item que ainda falta da v1.5.4: desinstalar um descartável e confirmar
   que não abre janela preta, com o registro mostrando o andamento.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
