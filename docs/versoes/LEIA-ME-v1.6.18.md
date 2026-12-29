# Otimizador do Covil v1.6.18 — Winget no escopo certo

Pacote instalado para o usuário (ex.: Deno) não desinstala nem
atualiza com privilégio de administrador — e o Otimizador roda
elevado para a proteção. Agora:

- Desinstalar pacote portátil do winget roda **sem elevação**
  (runas /trustlevel derruba o privilégio só para esse comando).
- "Atualizar todos os apps" faz **duas passadas**: escopo do
  usuário sem elevação e escopo da máquina elevado. Era por isso
  que alguns programas restavam mesmo depois de atualizar.
