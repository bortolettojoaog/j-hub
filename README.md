# J-HUB

Instalador e desinstalador único das ferramentas J (J-DASH, J-DB, jGit e as que vierem).

- **Instalar:** escolhe as ferramentas (todas marcadas por padrão), baixa o instalador do último GitHub Release de cada uma e instala em modo silencioso. O que já está instalado é detectado e mantido como está.
- **Desinstalar:** remove de uma vez o app e tudo o que ele deixa no Windows, ou seja, processos, desinstalador NSIS, credenciais do Cofre, AppData, registro, PATH, atalhos e linhas marcadas em arquivos de configuração. Documentos do usuário (ex.: `Documentos\J-DASH`) só são apagados se você marcar.
- **Atualizar as ferramentas:** **não** é papel do J-HUB. Atualizações das ferramentas ficam com o J-DASH e com cada uma. O J-HUB só atualiza a si mesmo.

## Um exe só: instalar, atualizar e desinstalar o J-HUB

| Situação | O que acontece |
|---|---|
| Rodar o `J-HUB_x.y.z_x64-setup.exe` sem nada instalado | Instala o J-HUB (por usuário, sem admin). |
| Rodar o setup de novo, **mesma versão** instalada | O instalador oferece **Reinstalar** ou **Desinstalar o J-HUB**. |
| Rodar o setup de uma **versão mais nova** | Atualiza por cima e mantém os dados. |
| Abrir o J-HUB com versão nova no GitHub | Aparece **"Atualizar agora"**. O app baixa o setup, instala em modo passivo (`/P /UPDATE /R`) e reabre sozinho. A checagem acontece a cada abertura. |
| J-HUB desatualizado tentando instalar ou desinstalar ferramentas | **Bloqueado até atualizar.** A lista de ferramentas e as regras de limpeza ficam embutidas no binário, e só a versão nova conhece ferramentas novas ou rastros novos. Sem rede, nada é bloqueado. A tela "O que desinstalar?" e a remoção só do J-HUB nunca são bloqueadas. No CLI, `--skip-update-check` ignora a trava. |
| Rodar um setup antigo com uma versão mais nova instalada | O instalador oferece **downgrade**, porque o setup instala só a versão que traz dentro. Para ficar na mais nova, abra o J-HUB e use "Atualizar agora". |
| Desinstalar pelo setup ou por **Aplicativos instalados** do Windows | Abre a tela **"O que desinstalar?"**: **Apenas o J-HUB** (padrão) ou **o J-HUB e as ferramentas selecionadas**. Cancelar ou fechar aborta sem apagar nada. |
| Aba **Desinstalar** do app | Lista as ferramentas e também o **J-HUB** (desmarcado). Com o J-HUB marcado, ele remove as ferramentas, fecha e se remove por último. |

Como funciona por baixo (`src-tauri/windows/hooks.nsh`):

- **`NSIS_HOOK_PREUNINSTALL`:** roda `j-hub.exe --uninstall-wizard` e espera. Saída 1 (cancelado) aborta a desinstalação. A tela é pulada em modo silencioso (`/S`, que o próprio J-HUB usa), passivo (`/P`) e de atualização (`/UPDATE`).
- **`NSIS_HOOK_POSTUNINSTALL`:** apaga `%APPDATA%\br.com.xmobots.jhub`, `%LOCALAPPDATA%\br.com.xmobots.jhub` (WebView) e `%TEMP%\j-hub`, exceto numa atualização.
- **A partir do app:** um app não apaga a pasta de onde está rodando. Por isso, um PowerShell separado (`self_uninstall.rs`) espera o J-HUB fechar e roda o desinstalador com `/S`.
- **O que fica:** `GITHUB_TOKEN` e a credencial do Git nunca são apagados, porque são compartilhados com outras ferramentas.

## Uso pela linha de comando

O mesmo exe:

```powershell
j-hub --list
j-hub --install                     # todas
j-hub --install j-dash,j-git        # só essas
j-hub --uninstall                   # mostra o plano, não apaga nada
j-hub --uninstall --yes             # remove todas as ferramentas
j-hub --uninstall --yes --self      # ...e o J-HUB por último
j-hub --uninstall j-db --yes --purge-documents
j-hub --uninstall-self              # só o J-HUB
j-hub --update-self                 # atualiza o J-HUB se houver versão nova
j-hub --github                      # de onde vem o acesso ao GitHub e a conta
j-hub --login                       # entra no GitHub pelo navegador
j-hub --set-token <token>           # valida e grava GITHUB_TOKEN
j-hub --forget-token
```

### Acesso ao GitHub (repositórios privados)

As ferramentas ficam em repositórios privados. O J-HUB procura acesso nesta ordem:

1. **`GITHUB_TOKEN` / `GH_TOKEN`:** primeiro do registro do usuário, depois do ambiente do processo. Um token explícito sempre manda.
2. **Credencial do Git da máquina:** quem já usa Git por HTTPS no Windows tem uma credencial do GitHub salva pelo Git Credential Manager. O J-HUB lê com `git credential fill` em modo silencioso, sem janela e sem copiar para outro lugar. Na maioria das máquinas de dev, não é preciso fazer nada.
3. **"Entrar com o GitHub":** o botão (ou `j-hub --login`) chama o mesmo `git credential fill` em modo interativo. O Credential Manager abre o login no navegador e guarda a credencial no Cofre do Windows. Não depende de OAuth App próprio.
4. **Colar um token:** fica em "Prefiro colar um token" no painel. O token é validado (login e escopo `repo`) e gravado em `GITHUB_TOKEN`, pela API do registro, para que nunca apareça em linha de comando.

Outros detalhes:

- **Quando o painel aparece:** na primeira abertura, só se nenhum acesso for encontrado ou se o acesso encontrado não servir (ex.: token expirado). Ao instalar algo que precisa de download sem acesso, ele também aparece.
- **No topo da tela:** aparece a conta conectada (`GitHub: @login`).
- **Requisito:** os passos 2 e 3 dependem do Git for Windows com o Credential Manager, que é o padrão da instalação.
- **Desinstalar** nunca apaga o `GITHUB_TOKEN` nem a credencial do Git.

## Adicionar uma ferramenta

1. Crie `tools/<id>.json` seguindo `tools/tool.schema.json` (use `tools/j-git.json` de modelo).
2. Garanta que o repositório publica um GitHub Release (não draft) com o instalador NSIS cujo nome casa com `release.asset`.
3. Rode `npm run test:rust`. O teste `manifestos_do_repositorio_sao_validos` valida o arquivo e a lista de ids esperada.

O `build.rs` embute todos os `tools/*.json` no binário, então não há código a alterar.

### O que declarar em `cleanup`

| Campo | Para quê | Observação |
|---|---|---|
| `credentials` | TargetNames no Cofre | Crate `keyring` (Rust) grava `<chave>.<service>`, então use `*.<service>`. Já o `keyring` do Python grava `<service>` e, em colisão, `<chave>@<service>`. |
| `registry` | chaves/valores em HKCU | Sem `value`, apaga a chave inteira. Chaves como `Run`, `Uninstall` e `Environment` só aceitam `value`. |
| `paths` | arquivos/pastas extras | Atalhos do Menu Iniciar e da Área de Trabalho. |
| `pathEntries` | pastas no PATH do usuário | |
| `markedLines` | linhas que o app escreveu em arquivos de terceiros | Tira só as linhas que contêm o marcador. |
| `links` | junções/symlinks | Remove só se for link, e o destino nunca é tocado. |

`dataDirs` aparece na tela de instalação e é sempre apagado. `documents` só é apagado com a opção de apagar documentos.

### Travas de segurança

- Só apaga caminhos estritamente **dentro** de `%LOCALAPPDATA%`, `%APPDATA%`, `%USERPROFILE%`, Documentos, Área de Trabalho ou `%TEMP%`. Nunca a raiz em si, nunca com `..`.
- Variável desconhecida no manifesto é erro. O J-HUB nunca apaga um caminho com `%VAR%` não expandida.
- Só mexe em HKCU.
- Uma falha num passo não interrompe os demais, e o relatório mostra cada passo.

## Versões, changelog e release

Cada versão gerada tem o seu changelog:

- **Quando é gerado:** `npm run versao` sobe o patch da versão (em `package.json`, `tauri.conf.json`, `Cargo.toml` e `Cargo.lock`). No mesmo passo, o `scripts/changelog.mjs` cria no `CHANGELOG.md` a seção da versão nova.
- **O que entra:** os commits feitos desde a versão anterior, agrupados por tipo. Commits de bump de versão ficam de fora.
- **Nada é escrito à mão:** o texto vem da mensagem do commit (conventional commits em português).
- **Repetir a versão não duplica:** regerar a mesma versão substitui a seção.

Push na `main` com uma versão que ainda não tem tag roda os testes, gera o setup NSIS e publica o GitHub Release `v<versão>`, usando essa seção como corpo.

```powershell
npm run versao                     # sobe a versão e gera a seção no CHANGELOG.md
git commit -am "chore: versão X.Y.Z"; git push
npm run changelog                  # regera a seção da versão atual
```

O mesmo fluxo vale nos repositórios das ferramentas (j-dash, j-db, j-git). O `scripts/changelog.mjs` é idêntico nos quatro; mudou aqui, copie para os outros.

## Desenvolvimento

```powershell
npm install
npm run tauri dev
npm test             # front (vitest)
npm run test:scripts # versao.mjs e changelog.mjs (node --test)
npm run test:rust    # núcleo (cargo test)
npm run tauri build  # gera o setup NSIS
```

Arquitetura (`src-tauri/src`):

- `manifest.rs`: modelo e validação dos manifestos.
- `paths.rs`: expansão de `%VAR%` e travas de segurança.
- `plan.rs`: manifesto → lista ordenada de ações (puro, serve ao dry-run).
- `executor.rs`: executa o plano através da porta `System`.
- `windows_system.rs`: implementação real (reg.exe, PowerShell, Cofre via `CredEnumerateW`/`CredDeleteW`, FS).
- `github.rs`: acesso ao GitHub (variável → credencial do Git → login → token), último release e download.
- `git_credential.rs`: `git credential fill/approve`, silencioso ou com login no navegador.
- `self_update.rs` / `self_uninstall.rs`: atualização e remoção do próprio J-HUB.
- `windows/hooks.nsh`: tela "O que desinstalar?" e limpeza dos dados no desinstalador NSIS.
- `hub.rs`: casos de uso compartilhados por `lib.rs` (comandos Tauri) e `cli.rs`.
