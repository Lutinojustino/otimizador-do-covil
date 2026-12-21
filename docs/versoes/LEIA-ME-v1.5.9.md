# Otimizador do Covil v1.5.9 — log nomeia o que apagou + Delta Force

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.5.8.

## O que mudou

1. **Log da limpeza nomeia cada item apagado.** Na v1.5.8 o registro
   só dizia "12 item(ns) apagado(s)" — sem os nomes, ninguém consegue
   conferir depois o que saiu. Agora cada item apagado entra no
   registro pelo nome/caminho, igual aos que falharam já entravam.

2. **Delta Force não é 5 MB.** O ícone de jogo Steam mora na pasta
   de ícones do cliente (`Steam\steam\games`), e o app media aquilo.
   Agora ícone dentro do cliente Steam é ignorado para medir, e a
   busca de pasta pelo nome também olha em `steamapps\common\<jogo>`
   (todas as bibliotecas). O tamanho passa a ser o da pasta do jogo.

## Roteiro de teste

1. Abrir (título v1.5.9), aba Desinstalar: Delta Force com tamanho
   de jogo de verdade (dezenas de GB), Cyberpunk 67,1 GB mantido.
2. "Escanear resíduos" de novo: o que já foi limpo não volta; se
   aparecer algo novo, conferir nome por nome antes de limpar.
3. Ainda falta: desinstalar um descartável sem janela preta.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
