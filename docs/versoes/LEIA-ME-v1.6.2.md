# Otimizador do Covil v1.6.2 — Edge: remoção no logon se resistir

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.6.1.

## O que mudou

Na v1.6.1 o Edge resistiu mesmo forçado ("Edge AINDA presente"):
arquivo em uso não apaga com o Windows aberto. Na v1.6.2 o botão
"Remover Microsoft Edge" faz, nesta ordem:

1. Trava anti-retorno por política do EdgeUpdate (só o navegador,
   pelo GUID; WebView2 continua atualizando).
2. Desinstalador oficial forçado (`--force-uninstall`).
3. Se resistir: desliga serviços/tarefas de atualização do Edge,
   toma posse da pasta pelo SID de administradores (sem depender do
   idioma do Windows) e apaga a pasta do navegador.
4. Se ainda assim estiver em uso: agenda a tarefa `CovilRemoverEdge`
   para o próximo logon, rodando como SYSTEM antes de qualquer
   programa segurar a pasta. Ela apaga a pasta e a entrada de
   desinstalação, e se remove sozinha. O registro manda reiniciar.
5. Resultado sempre conferido no disco, sem fingir sucesso.

Aviso honesto continua: atualização grande de recursos do Windows
pode ignorar a trava e trazer o Edge de volta; um clique resolve.

## Roteiro de teste

1. Abrir (título v1.6.2), aba "Debloat e drivers".
2. "Remover Microsoft Edge", confirmar, aceitar o UAC.
3. Se o registro mandar reiniciar: reinicie, faça login, abra o
   Otimizador e confira na aba Desinstalar que o Edge sumiu.
4. Me manda o print do registro (antes e/ou depois do reinício).

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
