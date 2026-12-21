# Otimizador do Covil v1.6.0 — debloat com Edge

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.5.9.

## O que mudou (aba Debloat e drivers)

1. **Botão "Remover Microsoft Edge"** (separado, com confirmação
   própria e UAC): remove pelo desinstalador oficial do Edge e
   confere se o msedge.exe sumiu do disco. O **WebView2 fica** de
   propósito — Teams, Outlook novo e outros programas dependem dele.
   Se o Windows Update trouxer o Edge de volta numa atualização
   grande, o registro avisa e é só remover de novo. Reinstalar:
   microsoft.com/edge. Use só tendo outro navegador como principal.

2. **Lista de bloat ampliada**: entraram Cortana, Widgets
   (WebExperience), Seu Telefone (YourPhone) e Portal de Realidade
   Mista, além dos que já estavam (Notícias, Clima, Clipchamp,
   Teams pessoal, Copilot, Solitaire, joguinhos de fábrica...).

3. **Spotify fora da lista de remoção.** A lista antiga tinha padrão
   genérico "*Spotify*" (e TikTok/Facebook/Netflix), que pegava o
   aplicativo instalado e usado, não só o atalho de fábrica. Agora
   só entra pacote da Microsoft e joguinho de fábrica conhecido.
   Xbox, Game Bar, Loja, Terminal, Fotos e Calculadora continuam
   preservados. Tudo removido pode voltar pela Microsoft Store.

## Roteiro de teste

1. Abrir (título v1.6.0), aba "Debloat e drivers".
2. "Listar bloat instalado": conferir a lista que aparece.
3. "Remover bloat seguro" se concordar com a lista; o registro
   nomeia o que saiu.
4. "Remover Microsoft Edge" só se o Chrome já for seu navegador
   principal; conferir no registro se confirmou a remoção.
5. Ainda falta, quando der: desinstalar um descartável sem janela
   preta (aba Desinstalar).

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
