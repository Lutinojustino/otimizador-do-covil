# Otimizador do Covil v1.6.8 — Driver de rede: plano B na instalação

Na v1.6.6/v1.6.7 o pacote oficial da ASUS baixou e o SHA-256
conferiu, mas o pnputil não trocou o driver ativo (continuou o
genérico da Microsoft de 2015). Na v1.6.8, se a versão não mudar
depois do pnputil, ele:

1. Mostra no registro quantos .inf o pacote tinha e a saída
   completa do pnputil com o código — diagnóstico de verdade,
   sem chute.
2. Tenta o instalador do próprio pacote (setup.exe), só com
   assinatura digital válida da Realtek/ASUS, em modo silencioso.
3. Reinicia o adaptador de rede para amarrar o driver novo e
   confere a versão de novo, com ping no fim.

Se mesmo assim não trocar, o registro agora diz o porquê
(pnputil/instalador) e o próximo passo é reiniciar o PC —
driver em uso às vezes só entra no boot.
