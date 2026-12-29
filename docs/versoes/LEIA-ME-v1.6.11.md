# Otimizador do Covil v1.6.11 — Inicialização: estado de item HKU

A v1.6.10 desligava o item escondido nas contas de serviço
(HKU\S-1-5-19 etc.), mas a lista continuava mostrando [LIGADO]:
a leitura do estado usava a unidade HKU:, que não existe por
padrão no PowerShell, e falhava em silêncio. Agora lê pelo
provedor Registry::HKEY_USERS e mostra [DESLIGADO] de verdade.
