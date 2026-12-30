# Changelog

Cada versão tem a sua seção, gerada automaticamente a partir dos commits feitos desde a versão anterior
(`scripts/changelog.mjs`, chamado pelo `scripts/versao.mjs` ao subir a versão). O mesmo texto vira o corpo
do GitHub Release. Não edite as seções à mão: para mudar o que aparece, escreva bem a mensagem do commit
(conventional commits em português: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `chore`...).

## [0.1.2] - 2026-12-30

### Novidades

- **cli:** --install e --uninstall --yes exigem o J-HUB atualizado, com --skip-update-check
- bloqueia instalar e desinstalar ferramentas enquanto houver versão nova do J-HUB

### Documentação

- documenta a trava de atualização e o setup antigo

## [0.1.1] - 2026-12-30

### Novidades

- telas de login no GitHub, atualização e desinstalação do J-HUB
- comandos e CLI de login, atualização e desinstalação do J-HUB
- J-HUB se atualiza e se desinstala, com tela "O que desinstalar?" no desinstalador
- **github:** usa a credencial do Git da máquina e login pelo navegador antes de pedir token
- **versao:** script de versão que gera o changelog ao subir a versão
- **changelog:** gera a seção de cada versão a partir dos commits

### Documentação

- documenta o exe único, o acesso ao GitHub e a desinstalação do J-HUB
- changelog da 0.1.0 e fluxo de versão no README

### Manutenção

- release usa a seção do changelog como corpo e roda os testes de scripts

## [0.1.0] - 2026-12-30

### Novidades

- telas de instalação, desinstalação e conexão com o GitHub
- modo CLI e comandos Tauri de instalar e desinstalar
- instalação pelo último GitHub Release com token em GITHUB_TOKEN
- núcleo de desinstalação com plano, travas de segurança e limpeza do Windows
- **tools:** adiciona manifestos de instalação e limpeza das ferramentas

### Documentação

- documenta uso, token e como adicionar ferramentas

### Manutenção

- workflow de testes e release na main
- estrutura base do app Tauri v2 + React
