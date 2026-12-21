# Otimizador do Covil v1.5.8 — pasta de jogo Steam desinstalado

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.5.7
(inclui a correção dela: achar a pasta do Health Tools pelo nome).

## O que mudou

Nem toda pasta em `Steam\steamapps\common` é jogo instalado: quando
um jogo é desinstalado, a pasta às vezes fica para trás ocupando
disco — com o C: a 18% livre, isso pesa.

Na v1.5.8, "Escanear resíduos" também cruza as pastas do
`steamapps\common` com os manifestos `appmanifest_*.acf` da Steam
(inclusive bibliotecas em outros discos, pelo `libraryfolders.vdf`):

- Pasta com manifesto = jogo instalado, não aparece.
- Pasta sem manifesto = jogo não instalado: aparece como
  "Pasta de jogo Steam sem manifesto — jogo não instalado, X GB
  ocupando disco (confira): caminho inteiro".
- `Steamworks Shared` e `Steam Controller Configs` são da própria
  Steam e nunca aparecem.
- Como toda órfã, só sai no "Limpar tudo, incl. órfãs", que lista
  cada pasta pelo caminho inteiro antes de apagar. Se alguma pasta
  for de jogo que você quer manter, use "Ignorar selecionado".

## Roteiro de teste

1. Abrir (título v1.5.8), aba Desinstalar.
2. Conferir o Health Tools com tamanho real (correção da v1.5.7).
3. "Escanear resíduos": conferir se as pastas Steam listadas são
   mesmo de jogos que você não tem mais instalados, e os tamanhos.
   NÃO limpar ainda sem conferir nome por nome — me manda o print.
4. Ainda falta: desinstalar um descartável sem janela preta.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
