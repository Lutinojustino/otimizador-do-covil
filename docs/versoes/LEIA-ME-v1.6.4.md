# Otimizador do Covil v1.6.4 — Edge fora sem quebrar o WebView2

Correção de um defeito meu nas v1.6.1–v1.6.3: para apagar a pasta do
Edge, o Otimizador desligava os serviços e as tarefas do EdgeUpdate
— mas esse atualizador é compartilhado com o **WebView2**, que outros
programas usam. Do jeito que estava, o WebView2 ficava sem receber
atualização, contrariando a promessa de que ele ficaria intacto.

Na v1.6.4:

1. Os serviços/tarefas do EdgeUpdate só ficam desligados enquanto a
   pasta do navegador está sendo removida.
2. Com o Edge fora (apagado ou renomeado), eles são **religados no
   padrão**: `edgeupdate` Automático, `edgeupdatem` Manual, tarefas
   reativadas. O registro nomeia isso.
3. Quem impede o navegador de voltar continua sendo a trava por
   política (só o GUID do Edge), não o serviço desligado.
4. Se cair no plano de remoção no próximo logon, a própria tarefa
   religa os serviços depois de remover.
5. **Já rodou a v1.6.3 e o Edge sumiu?** Rode a v1.6.4 e clique em
   "Remover Microsoft Edge" de novo: com o Edge já fora, ela só
   reaplica a trava e religa o atualizador do WebView2.

## Teste

1. Abrir a v1.6.4 (título confere a versão), aba "Debloat e drivers".
2. "Remover Microsoft Edge", confirmar, aceitar o UAC.
3. O registro tem que dizer Edge removido (ou já fora) **e**
   "Serviços e tarefas do EdgeUpdate religados".
4. Conferir na aba Desinstalar (Atualizar lista) que o Edge não está
   mais lá. Sem reiniciar o PC, salvo o plano de logon se nem
   renomear a pasta der.

Aviso honesto de sempre: atualização grande de recursos do Windows
pode ignorar a trava e trazer o Edge de volta; um clique resolve.
Reinstalar por vontade própria: microsoft.com/edge.
