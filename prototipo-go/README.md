# Otimizador do Covil — Windows

Aplicativo **só de otimização do Windows**, usando a identidade visual do Covil do Lutino
(paleta oficial da especificação de 19/12/2026). Não é a central do Covil: sem cortes,
sem Roleta, sem serviços, sem redes.

## Como usar

1. Descompacte o zip.
2. Dê dois cliques em `OtimizadorDoCovil.exe`.
3. O navegador abre sozinho com o app (roda local, em 127.0.0.1, sem instalar nada).
4. Para fechar, feche a janela preta do programa.

Se o Windows mostrar o aviso do SmartScreen (app sem assinatura paga):
**Mais informações → Executar assim mesmo**.

## O que faz

- **Diagnóstico**: RAM, disco do Windows, temporários, tempo ligado, Modo de Jogo,
  transparência, programas na inicialização e plano de energia, com alertas diretos.
- **Modo Live** (1 clique, reversível): Alto desempenho + Modo de Jogo +
  transparência desligada + DNS limpo. Botão de reverter ao lado.
- **Limpeza segura**: temporários com mais de 1 dia (em uso é ignorado),
  Lixeira com confirmação, atalhos oficiais de armazenamento.
- **Desempenho um por um**: energia, Modo de Jogo, transparência e efeitos visuais,
  sempre com o caminho de volta.
- **Rede**: limpar cache de DNS e teste de ping.
- **Manutenção oficial**: ponto de restauração, SFC, Windows Update e otimizar unidades.

Antes da primeira alteração, o estado anterior (energia, Modo de Jogo, transparência)
é salvo em `backup-otimizador.json`, ao lado do `.exe`.

## O que não faz (de propósito)

Não desativa antivírus/Defender, não apaga arquivo pessoal, não “limpa registro”,
não promete ganho de FPS e não instala nada. Ações destrutivas (Lixeira) e as que
pedem administrador (ponto de restauração, SFC) pedem confirmação antes.

## Código-fonte

`codigo-fonte/` traz o fonte completo (Go, sem dependências; interface em HTML/CSS/JS
embutida no executável). Compilar para Windows:

```
GOOS=windows GOARCH=amd64 go build -o OtimizadorDoCovil.exe .
```
