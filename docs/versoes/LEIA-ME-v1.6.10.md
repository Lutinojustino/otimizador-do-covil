# Otimizador do Covil v1.6.10 — Inicialização: item escondido em HKU

O OneDriveSetup não estava na pasta Inicializar: ele mora no
registro das contas de serviço do Windows
(HKU\S-1-5-19\...\Run, comando OneDriveSetup.exe /thfirstsetup),
e por isso aparecia duas vezes e o app não desligava.
Agora a aba Inicialização reconhece item em HKU\<conta> e desliga
pelo StartupApproved daquela mesma conta, do jeito oficial do
Windows, sem apagar registro nenhum. Item de conta de serviço
pode pedir administrador (UAC do próprio app).
