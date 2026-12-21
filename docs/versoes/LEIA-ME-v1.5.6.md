# Otimizador do Covil v1.5.6 — tamanho real, não o declarado

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.5.5.

## O que mudou

Na v1.5.5 só era medido quem vinha zerado do Windows. Quem vinha com
tamanho declarado estranho passava direto — exemplo real: Microsoft
Update Health Tools aparecendo com "1 MB", que é o número que o
instalador declarou no registro, não o tamanho da pasta dele.

Na v1.5.6, **todo programa com pasta é medido em segundo plano** ao
abrir a lista, e o tamanho exibido é o real da pasta:

- Zerado (Steam/Epic): ganha o tamanho medido, como na v1.5.5.
- Declarado estranho: é corrigido pelo medido. Nos detalhes aparece
  "X (medido na pasta; o Windows registrou Y)" para você ver a diferença.
- Cache de 7 dias continua valendo: nas próximas aberturas a lista já
  vem com os tamanhos medidos, sem medir tudo de novo.
- Se a pasta for grande demais para medir rápido, fica o tamanho
  declarado (ou "tamanho não informado", se nem declarado houver).
  Nunca 0 MB, nunca em branco.

Tudo da v1.5.4/v1.5.5 continua: desinstalar sem janela preta, lista
travada durante, sucesso só com entrada fora do registro, Claude fora
dos resíduos, caminho inteiro visível e "Ignorar selecionado".

## Roteiro de teste

1. Abrir (título v1.5.6), aba Desinstalar, esperar a lista se atualizar.
2. Conferir o Microsoft Update Health Tools: o tamanho deve sair do
   "1 MB" declarado para o tamanho real da pasta dele; clicando nele,
   os detalhes mostram medido x registrado.
3. Conferir os jogos do topo (Cyberpunk, Delta Force, Fortnite).
4. Fechar e abrir de novo: lista já completa pelo cache.
5. Item que ainda falta: desinstalar um descartável sem janela preta.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
