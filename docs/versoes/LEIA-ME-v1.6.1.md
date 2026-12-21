# Otimizador do Covil v1.6.1 — Edge fora e sem voltar sozinho

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.6.0.

## O que mudou

Pela aba Desinstalar, o Edge recusa a desinstalação comum (código 93)
e volta na atualização do Windows. Agora:

1. **Aba Desinstalar**: selecionar o Microsoft Edge e mandar
   desinstalar mostra o caminho certo, em vez de tentar e falhar.
2. **Botão "Remover Microsoft Edge"** (aba Debloat) ficou completo:
   - força a remoção pelo desinstalador oficial (`--force-uninstall`);
   - se ele recusar mesmo assim, para os serviços de atualização do
     Edge e apaga a pasta do navegador (EdgeWebView/EdgeCore ficam);
   - **trava anti-retorno**: política do EdgeUpdate proibindo
     reinstalar/atualizar o navegador Edge — só ele, pelo GUID dele.
     O WebView2 continua atualizando normalmente;
   - confere se o `msedge.exe` sumiu e diz o resultado sem fingir.
3. Aviso honesto no registro: atualização grande de recursos do
   Windows pode ignorar a trava e trazer o Edge de volta. Se voltar,
   um clique neste botão resolve de novo.

## Roteiro de teste

1. Abrir (título v1.6.1), aba "Debloat e drivers".
2. "Remover Microsoft Edge", confirmar, aceitar o UAC.
3. Conferir o registro: remoção confirmada + trava aplicada.
4. Conferir na aba Desinstalar que o Edge sumiu da lista (Atualizar
   lista) e que o Chrome continua abrindo normal.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
