# Histórico de versões

Projeto em construção. As versões até a v1.6.4 foram publicadas neste
repositório em 21/12/2026, na ordem em que foram feitas e testadas no PC
do autor (19–20/12/2026). As v1.6.5–v1.6.20 entraram no repositório em
29/12/2026; a v1.6.20 ainda está em teste no Windows real e não foi
aprovada.

- **prototipo-go** — protótipo em Go com interface web local.
- **v1.4.0** — Rust nativo Win32, sem navegador/Electron, zero dependências.
- **v1.4.1** — janela redimensionável e nota de saúde com motivos.
- **v1.4.2** — limpeza em área do sistema pede UAC na hora.
- **v1.5.0** — evolução da base Rust.
- **v1.5.1** — ajustes finos da linha 1.5.
- **v1.5.2** — ajustes finos da linha 1.5.
- **v1.5.3** — versão auditada e testada no Windows real.
- **v1.5.4-preliminar** — primeira tentativa com o número 1.5.4.
- **v1.5.4** — desinstalar sem janela preta e órfã sem falso positivo.
- **v1.5.5** — tamanho medido preenchendo a lista, cache de 7 dias.
- **v1.5.6** — mede a pasta de todos os programas.
- **v1.5.7** — acha a pasta pelo nome quando o registro não traz.
- **v1.5.8** — resíduo de jogo Steam sem manifesto.
- **v1.5.9** — log nomeia o que apagou; Delta Force com tamanho real.
- **v1.6.0** — debloat ampliado e botão Remover Microsoft Edge.
- **v1.6.1** — Edge forçado com trava anti-retorno.
- **v1.6.2** — remoção do Edge no logon se resistir.
- **v1.6.3** — Edge fora sem reiniciar, renomeando a pasta em uso.
- **v1.6.4** — religa o EdgeUpdate depois para o WebView2 seguir atualizando.
- **v1.6.5** — rede dentro do Otimizador: diagnóstico, otimizar/restaurar com backup e busca de driver.
- **v1.6.6** — driver de rede automático pelo fabricante (ASUS, SHA-256) e avisos de desatualizado.
- **v1.6.7** — botão de atualizar driver de rede também na aba Debloat e drivers.
- **v1.6.8** — plano B na instalação do driver: diagnóstico do pnputil e instalador assinado.
- **v1.6.9** — inicialização: atalho da pasta Inicializar desliga de verdade, sem apagar.
- **v1.6.10** — inicialização: item escondido nas contas de serviço (HKU) desliga pelo StartupApproved.
- **v1.6.11** — inicialização: estado de item HKU lido pelo provedor Registry::HKEY_USERS.
- **v1.6.12** — desinstalar: botão Maiores primeiro.
- **v1.6.13** — pausar o Windows Update por 35 dias, retomando no mesmo botão.
- **v1.6.14** — pausar Windows Update + resumo legível do winget; documentos vão no zip.
- **v1.6.15** — atualizar apps como administrador quando o pacote exige.
- **v1.6.16** — winget lista os programas pelo nome, com versão atual → nova.
- **v1.6.17** — desinstalar pacote portátil do winget pelo próprio winget.
- **v1.6.18** — winget no escopo certo: usuário sem elevação, máquina elevado.
- **v1.6.19** — atualizar apps: instalador na tela para quem não aceita modo silencioso.
- **v1.6.20** — inicialização sem duplicar: uma linha por programa, com as fontes. **Em teste, ainda não aprovada.**

Notas detalhadas das versões v1.5.4 em diante em [`docs/versoes/`](docs/versoes/).
