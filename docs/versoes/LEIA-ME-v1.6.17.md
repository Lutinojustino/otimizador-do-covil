# Otimizador do Covil v1.6.17 — Desinstalar pacote portátil do winget

Programa instalado pelo winget como pacote portátil (ex.: Deno em
AppData\Local\Microsoft\WinGet\Packages\DenoLand.Deno_...) tinha o
desinstalador registrado falhando e a entrada continuava no
registro. Agora o app reconhece esse tipo de pacote pela pasta,
tira o ID do nome dela e desinstala pelo próprio winget,
conferindo depois se a entrada saiu do registro e procurando
resíduo, igual aos outros.
