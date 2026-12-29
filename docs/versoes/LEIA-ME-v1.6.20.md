# Otimizador do Covil v1.6.20 — Inicialização sem duplicar

A aba Inicialização mostrava o mesmo programa várias vezes
(AMDNoiseSuppression três vezes) e contava 11 programas, enquanto
o Gerenciador de Tarefas mostrava menos. O Windows devolve uma
entrada por fonte (HKCU, HKLM, HKLM 32 bits, pasta Inicializar);
agora o Otimizador agrupa por programa, mostra uma linha só com a
fonte indicada entre parênteses, e a contagem — inclusive o
desconto na nota de saúde — usa a lista sem duplicar.

Ligar/desligar alcança todas as fontes do programa de uma vez,
do jeito oficial do Windows (StartupApproved), sem apagar nada e
reversível aqui mesmo, igual ao Gerenciador de Tarefas.
