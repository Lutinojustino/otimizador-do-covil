# Otimizador do Covil v1.6.6 — Ele busca, baixa e instala o driver certo

O botão **Driver de rede: buscar** (Sistema e extras > Rede avançada)
agora faz o ciclo completo sozinho, analisando a máquina:

1. Lê placa-mãe, Windows e o driver de rede instalado.
2. Placa ASUS: consulta a API oficial da ASUS pelo **modelo exato**
   da placa e pelo Windows (10 ou 11), acha o driver LAN mais novo,
   compara com o instalado e, se estiver desatualizado, **baixa o
   pacote direto do CDN oficial** — sem abrir site, sem captcha.
   Vale para qualquer placa ASUS, não só a do Covil.
3. Confere o **SHA-256** publicado pela ASUS; se não bater, aborta.
4. Cria ponto de restauração, exporta o driver atual e instala pelo
   pnputil (só entra se casar com o hardware). Retesta link e ping.
5. Outra marca de placa: usa instalador já baixado nos Downloads
   (assinatura conferida) ou abre a página oficial da Realtek.

## Avisos de desatualizado

- O diagnóstico da tela inicial agora avisa, com ⚠:
  **driver de rede desatualizado** (genérico da Microsoft ou com
  mais de 2 anos), **driver de vídeo antigo** e **programas com
  atualização disponível** (contagem do winget), dizendo onde clicar.
- "Ver drivers" (aba Debloat e drivers) marca cada driver velho com
  ⚠ DESATUALIZADO e fecha com a contagem e o caminho de atualização.

## Teste

1. Abrir a v1.6.6: o diagnóstico deve apontar o driver de rede
   de 2015 como desatualizado.
2. Sistema e extras > "Driver de rede: buscar", confirmar, UAC.
3. Ele deve consultar a ASUS pela TUF GAMING B450M-PRO II, baixar o
   LAN 10.77.50.807 (Windows 10), conferir o SHA-256 e instalar.
4. Conferir no registro a versão nova e o ping; "Diagnóstico de
   rede" confirma. Se algo piorar, Reverter Driver no Gerenciador
   de Dispositivos ou o ponto de restauração criado.
