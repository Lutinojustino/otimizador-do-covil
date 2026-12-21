# Otimizador do Covil v1.6.3 — Edge fora sem reiniciar

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.6.2.

## O que mudou

A v1.6.2 mandava reiniciar o PC para o Edge sair. Ninguém merece.
Na v1.6.3, se a pasta do Edge estiver em uso e não apagar:

1. **Renomeia a pasta** `Application` para
   `Application.removido-covil` — renomear costuma funcionar mesmo
   com arquivo em uso. O Edge some do caminho oficial na hora, a
   entrada de desinstalação é removida e o navegador deixa de
   existir, **sem reiniciar**.
2. A pasta renomeada é apagada sozinha no próximo logon (tarefa
   `CovilLimparEdge`, roda uma vez e se remove) — isso só libera o
   espaço em disco depois, não trava ninguém.
3. Só se nem renomear der é que cai no plano antigo: remoção no
   próximo logon com instrução de reiniciar.

Trava anti-retorno e WebView2 intacto continuam como na v1.6.2.

## Roteiro de teste

1. Abrir (título v1.6.3), aba "Debloat e drivers".
2. "Remover Microsoft Edge", confirmar, aceitar o UAC.
3. Conferir o registro e a aba Desinstalar (Atualizar lista):
   Edge fora da lista, sem reiniciar o PC.
4. Me manda o print do registro.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
