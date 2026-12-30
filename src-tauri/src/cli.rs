//! Modo linha de comando do mesmo executável (`j-hub.exe --install`, `--uninstall`...).

use crate::executor::Status;
use crate::hub::{self, Stage};
use crate::plan::UninstallOptions;

const HELP: &str = "\
J-HUB: instala e desinstala de uma vez as ferramentas J

Uso:
  j-hub --list                              lista as ferramentas e o que está instalado
  j-hub --install [ids]                     instala (todas, ou só as ids separadas por vírgula)
  j-hub --uninstall [ids] [opções]          mostra o plano de remoção (nada é apagado sem --yes)
      --yes                                 executa a remoção de verdade
      --purge-documents                     apaga também os documentos do usuário (ex.: Documentos\\J-DASH)
      --self                                no fim, desinstala também o próprio J-HUB
  j-hub --uninstall-self                    desinstala só o J-HUB (as ferramentas ficam)
  j-hub --update-self                       atualiza o J-HUB se houver versão nova no GitHub
  j-hub --github                            mostra de onde vem o acesso ao GitHub e a conta
  j-hub --login                             entra no GitHub pelo navegador (Git Credential Manager)
  j-hub --set-token <token>                 valida e grava GITHUB_TOKEN nas variáveis do usuário
  j-hub --forget-token                      apaga GITHUB_TOKEN das variáveis do usuário

Com versão nova do J-HUB publicada, --install e --uninstall --yes recusam rodar até atualizar
(--skip-update-check ignora). Sem rede, seguem normalmente.

Acesso ao GitHub, nesta ordem: GITHUB_TOKEN/GH_TOKEN, credencial do Git da máquina, --login, --set-token.

Exemplos:
  j-hub --install j-dash,j-git
  j-hub --uninstall --yes
";

pub fn is_cli(args: &[String]) -> bool {
    args.first().is_some_and(|a| a.starts_with("--"))
}

/// Ids depois do comando (`j-dash,j-git` ou `j-dash j-git`), até a próxima opção.
fn ids_after(args: &[String]) -> Vec<String> {
    args.iter()
        .skip(1)
        .take_while(|a| !a.starts_with("--"))
        .flat_map(|a| a.split(','))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "all")
        .collect()
}

#[cfg(windows)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}

pub fn run(args: &[String]) -> i32 {
    #[cfg(windows)]
    attach_console();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let result = match args[0].as_str() {
        "--list" => list(),
        "--install" => ensure_up_to_date(has("--skip-update-check")).and_then(|_| install(&ids_after(args))),
        "--uninstall" => {
            // a pré-visualização (sem --yes) não apaga nada, então não precisa da versão mais nova
            let guard = if has("--yes") { ensure_up_to_date(has("--skip-update-check")) } else { Ok(()) };
            guard
                .and_then(|_| uninstall(&ids_after(args), has("--yes"), has("--purge-documents")))
                .and_then(|code| if has("--self") && has("--yes") { uninstall_self() } else { Ok(code) })
        }
        "--uninstall-self" => uninstall_self(),
        "--update-self" => update_self(),
        "--github" => github_status(),
        "--login" => crate::github::login_with_git().map(|login| {
            println!("Conectado como @{login} (credencial guardada pelo Git Credential Manager).");
            0
        }),
        "--set-token" => match args.get(1) {
            Some(t) => crate::github::save_token(t).map(|login| {
                println!("Token de @{login} salvo em GITHUB_TOKEN (variáveis de ambiente do usuário). Terminais novos já enxergam.");
                0
            }),
            None => Err(format!("informe o token: j-hub --set-token <token>\nCrie um em {}", crate::github::NEW_TOKEN_URL)),
        },
        "--forget-token" => crate::github::forget_token().map(|_| println!("GITHUB_TOKEN apagado das variáveis do usuário.")).map(|_| 0),
        "--help" | "-h" => {
            print!("{HELP}");
            Ok(0)
        }
        other => Err(format!("opção desconhecida: {other}\n\n{HELP}")),
    };
    result.unwrap_or_else(|e| {
        eprintln!("erro: {e}");
        1
    })
}

fn github_status() -> Result<i32, String> {
    let s = crate::github::token_status();
    match (s.source.as_deref(), s.login, s.problem) {
        (None, ..) => println!("GitHub: sem acesso. Rode `j-hub --login` (navegador) ou `j-hub --set-token <token>`."),
        (Some(src), Some(login), _) => println!("GitHub: @{login} (via {})", if src == "git" { "credencial do Git" } else { src }),
        (Some(src), None, problem) => println!("GitHub: acesso em {src} não serve: {}", problem.unwrap_or_default()),
    }
    Ok(0)
}

/// Recusa instalar/desinstalar ferramentas com o J-HUB desatualizado: as regras novas vêm na versão nova.
/// Sem rede ou sem resposta do GitHub, segue com o que tem (só avisa).
fn ensure_up_to_date(skip: bool) -> Result<(), String> {
    if skip {
        return Ok(());
    }
    match crate::self_update::check() {
        Ok(s) if s.available => Err(format!(
            "há uma versão nova do J-HUB (v{} → v{}); atualize antes com `j-hub --update-self` (ou rode com --skip-update-check)",
            s.current,
            s.latest.unwrap_or_default()
        )),
        Ok(_) => Ok(()),
        Err(e) => {
            eprintln!("aviso: não consegui verificar se há versão nova do J-HUB ({e}); seguindo com as regras desta versão.");
            Ok(())
        }
    }
}

fn uninstall_self() -> Result<i32, String> {
    crate::self_uninstall::schedule()?;
    println!("Desinstalação do J-HUB agendada: termina em alguns segundos, depois que este processo fechar.");
    Ok(0)
}

fn update_self() -> Result<i32, String> {
    let status = crate::self_update::check()?;
    if !status.available {
        println!("J-HUB v{} já é a versão mais nova.", status.current);
        return Ok(0);
    }
    println!("Atualizando o J-HUB v{} → v{}...", status.current, status.latest.unwrap_or_default());
    crate::self_update::apply(|_| {})?;
    println!("Instalador aberto em modo passivo; o J-HUB reabre no fim.");
    Ok(0)
}

fn list() -> Result<i32, String> {
    for t in hub::list()? {
        let status = t.installed_version.map(|v| format!("instalado v{v}")).unwrap_or_else(|| "não instalado".into());
        println!("{:<8} {:<8} {}", t.id, t.name, status);
        println!("         instalação: {}", t.install_dir);
        for d in &t.data_dirs {
            println!("         dados:      {d}");
        }
        for d in &t.documents {
            println!("         documentos: {} ({})", d.path, d.label);
        }
    }
    Ok(0)
}

fn install(ids: &[String]) -> Result<i32, String> {
    let failures = hub::install(ids, &mut |p| match (p.stage, p.percent) {
        (Stage::Downloading, Some(pct)) if pct % 10 != 0 => {}
        (_, Some(pct)) => println!("[{}] {} {pct}%", p.tool_id, p.message),
        (stage, None) => println!("[{}] {}{}", p.tool_id, if stage == Stage::Failed { "FALHOU: " } else { "" }, p.message),
    })?;
    Ok(if failures == 0 { 0 } else { 2 })
}

fn uninstall(ids: &[String], yes: bool, purge_documents: bool) -> Result<i32, String> {
    let dry_run = !yes;
    if dry_run {
        println!("Pré-visualização (nada será apagado; rode de novo com --yes para executar):\n");
    }
    let report = hub::uninstall(ids, UninstallOptions { purge_documents }, dry_run, &mut |s| {
        let mark = match s.status {
            Status::Planned => "·",
            Status::Done => "✔",
            Status::Nothing => "–",
            Status::Failed => "✘",
            Status::Blocked => "⛔",
        };
        let detail = if s.detail.is_empty() { String::new() } else { format!("  ({})", s.detail) };
        println!("[{}] {mark} {}{detail}", s.tool_id, s.action);
    })?;
    let problems = report.iter().filter(|s| matches!(s.status, Status::Failed | Status::Blocked)).count();
    if problems > 0 {
        println!("\n{problems} passo(s) com problema; veja acima.");
    }
    Ok(if problems == 0 { 0 } else { 2 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn ids_aceitam_virgula_espaco_e_param_nas_opcoes() {
        assert_eq!(ids_after(&args("--install j-dash,j-git")), ["j-dash", "j-git"]);
        assert_eq!(ids_after(&args("--uninstall j-db --yes")), ["j-db"]);
        assert!(ids_after(&args("--uninstall --yes")).is_empty());
        assert!(ids_after(&args("--install all")).is_empty());
    }
}
