# Otimizador do Covil v1.5.4 — correções do teste real de 19/12/2026

Portátil: é só abrir `OtimizadorDoCovil.exe`. Não precisa instalar por cima da v1.5.3 para testar; se aprovar, substitui o executável antigo.

## O que mudou

1. **Sem janela preta ao desinstalar.** O desinstalador agora é lançado direto, sem passar por `cmd.exe` visível. Desinstalação silenciosa roda sem console nenhum e o registro avisa o andamento a cada 30s. Se o desinstalador pedir administrador, o app pede o UAC. Cmd só aparece como último recurso interno e oculto (.bat/.cmd ou comando com operador de shell).
2. **Lista travada durante a desinstalação** (e durante o escaneamento de resíduos): não dá mais para trocar a seleção no meio do processo.
3. **Sucesso só com prova:** se a entrada continuar no registro, o app diz "NÃO confirmada" e não lista resíduo nem oferece limpeza.
4. **Tamanho zerado não é mais "0 MB".** Muito programa instalado não informa o tamanho ao Windows (EstimatedSize vazio). Agora aparece "não informado pelo Windows" e o app mede a pasta em segundo plano, mostrando o valor medido. Versão/fabricante vazios também viram "não informada/não informado".
5. **Pasta de programa vivo não é órfã.** A varredura cruza registro inteiro (sem filtrar), pacotes da Microsoft Store, atalhos e seus alvos, processos e serviços antes de acusar uma pasta. O "sem uso" agora olha o arquivo mais recente dentro da pasta, não a data da pasta de cima. (Caso real: a pasta do Claude, instalado, foi acusada na v1.5.3.)
6. **Caminho inteiro visível:** lista de resíduos com barra horizontal; clicar num resíduo mostra o caminho completo nos detalhes.
7. **"Ignorar selecionado (não é resíduo)":** falso positivo confirmado por você sai da lista e não volta nos próximos escaneamentos.
8. **"Limpar tudo, incl. órfãs" lista as pastas órfãs pelo caminho completo** na confirmação, nome por nome, antes de apagar qualquer coisa.

## Roteiro de teste (nessa ordem)

1. Abrir e conferir o título "Otimizador do Covil v1.5.4" e a proteção do ponto de restauração.
2. Aba Desinstalar: selecionar o Fortnite (ou outro que mostrava 0 MB). Esperado: tamanho medido na pasta ou "não informado pelo Windows" — nunca 0 MB.
3. "Escanear resíduos": a pasta do Claude **não** pode aparecer. Se aparecer, clicar nela (caminho inteiro nos detalhes), usar "Ignorar selecionado", escanear de novo e confirmar que sumiu — e me mandar print, porque aí o cruzamento ainda tem furo.
4. Desinstalar um programa descartável: nenhuma janela preta; registro mostrando o andamento; lista travada até terminar; no fim, sucesso com código de saída ou "NÃO confirmada" honesto.
5. Só depois disso, "Limpar resíduos" se sobrar resíduo comprovado do programa desinstalado.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências; 5 testes da separação do comando de desinstalação passando).
