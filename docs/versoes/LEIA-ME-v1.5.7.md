# Otimizador do Covil v1.5.7 — achar a pasta de quem não registra

Portátil: é só abrir `OtimizadorDoCovil.exe`. Substitui a v1.5.6.

## O que mudou

Na v1.5.6 o Microsoft Update Health Tools continuou "1 MB": ele não
registra pasta de instalação nem ícone útil, então não havia pasta
para medir e o tamanho declarado passava.

Na v1.5.7, quando o registro não traz pasta, o app procura uma pasta
com o nome exato do programa nos lugares padrão (Program Files,
Program Files (x86), AppData\Local\Programs, AppData\Local,
ProgramData, AppData\Roaming) e só usa se ela existir de verdade.
É só para medir o tamanho — limpeza de resíduo continua usando só a
pasta oficial do registro, nunca essa pasta encontrada.

Com isso o Health Tools deve sair do "1 MB" declarado para o tamanho
real de `C:\Program Files\Microsoft Update Health Tools`, e nos
detalhes aparece "medido na pasta; o Windows registrou 1 MB".

## Roteiro de teste

1. Abrir (título v1.5.7), aba Desinstalar, esperar a lista atualizar.
2. Microsoft Update Health Tools: tamanho real e pasta preenchida.
3. Hogwarts Legacy 73,8 GB e demais jogos com tamanho (já ok na v1.5.6).
4. Fechar e abrir de novo: cache mantém tudo.
5. Ainda falta: desinstalar um descartável sem janela preta.

Código-fonte completo em `codigo-fonte/` (Rust, zero dependências).
