# Otimizador do Covil v1.6.9 — Inicialização: atalho da pasta também desliga

Item que fica na pasta Inicializar (atalho, tipo OneDriveSetup)
antes só recebia um aviso para apagar na mão. Agora o clique duplo
desliga de verdade: o atalho é **movido** para
%LOCALAPPDATA%\OtimizadorDoCovil\inicializar-desligados — nada é
apagado, e religar é mover o arquivo de volta para shell:startup.
Vale para a pasta do usuário e para a pasta comum (ProgramData),
e pega duplicados com o mesmo nome de uma vez.
