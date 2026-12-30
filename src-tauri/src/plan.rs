//! Plano de desinstalação: transforma um manifesto numa lista ordenada de ações, sem tocar no sistema.
//! A mesma lista serve para a pré-visualização (dry-run) e para a execução.

use crate::manifest::Tool;
use crate::paths::Vars;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Action {
    QuitApp { exe: PathBuf, args: Vec<String> },
    KillProcessesUnder { dir: PathBuf },
    RunUninstaller { uninstall_key: String, install_dir: PathBuf },
    RemovePathEntry { dir: PathBuf },
    DeleteCredentials { pattern: String },
    DeleteRegistryValue { key: String, value: String },
    DeleteRegistryKey { key: String },
    RemoveMarkedLines { file: PathBuf, marker: String },
    RemoveLink { path: PathBuf },
    RemovePath { path: PathBuf },
}

impl Action {
    pub fn describe(&self) -> String {
        match self {
            Action::QuitApp { exe, args } => format!("Fechar o app ({} {})", exe.display(), args.join(" ")),
            Action::KillProcessesUnder { dir } => format!("Encerrar processos rodando de {}", dir.display()),
            Action::RunUninstaller { uninstall_key, .. } => format!("Rodar o desinstalador ({uninstall_key})"),
            Action::RemovePathEntry { dir } => format!("Tirar do PATH do usuário: {}", dir.display()),
            Action::DeleteCredentials { pattern } => format!("Apagar credenciais do Cofre: {pattern}"),
            Action::DeleteRegistryValue { key, value } => format!("Apagar valor do registro: {key} → {value}"),
            Action::DeleteRegistryKey { key } => format!("Apagar chave do registro: {key}"),
            Action::RemoveMarkedLines { file, marker } => format!("Tirar linhas \"{marker}\" de {}", file.display()),
            Action::RemoveLink { path } => format!("Remover atalho de pasta: {}", path.display()),
            Action::RemovePath { path } => format!("Apagar {}", path.display()),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UninstallOptions {
    /// apaga também o conteúdo do usuário declarado em `documents` (ex.: Documentos\J-DASH)
    pub purge_documents: bool,
}

pub fn uninstall_plan(tool: &Tool, vars: &Vars, opts: UninstallOptions) -> Result<Vec<Action>, String> {
    let expand = |raw: &String| vars.expand(raw);
    let install_dir = vars.expand(&tool.install.dir)?;
    let c = &tool.cleanup;
    let mut plan = Vec::new();

    if !tool.install.quit_args.is_empty() {
        plan.push(Action::QuitApp { exe: install_dir.join(&tool.install.exe), args: tool.install.quit_args.clone() });
    }
    plan.push(Action::KillProcessesUnder { dir: install_dir.clone() });
    plan.push(Action::RunUninstaller { uninstall_key: tool.install.uninstall_key.clone(), install_dir: install_dir.clone() });
    for dir in &c.path_entries {
        plan.push(Action::RemovePathEntry { dir: expand(dir)? });
    }
    for pattern in &c.credentials {
        plan.push(Action::DeleteCredentials { pattern: pattern.clone() });
    }
    for entry in &c.registry {
        plan.push(match &entry.value {
            Some(value) => Action::DeleteRegistryValue { key: entry.key.clone(), value: value.clone() },
            None => Action::DeleteRegistryKey { key: entry.key.clone() },
        });
    }
    for m in &c.marked_lines {
        plan.push(Action::RemoveMarkedLines { file: expand(&m.file)?, marker: m.marker.clone() });
    }
    // links antes das pastas: o destino de uma junção nunca pode ser alcançado por uma remoção recursiva
    for link in &c.links {
        plan.push(Action::RemoveLink { path: expand(link)? });
    }
    plan.push(Action::RemovePath { path: install_dir });
    for path in tool.data_dirs.iter().chain(&c.paths) {
        plan.push(Action::RemovePath { path: expand(path)? });
    }
    if opts.purge_documents {
        for doc in &tool.documents {
            plan.push(Action::RemovePath { path: expand(&doc.path)? });
        }
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        Vars::new([
            ("LOCALAPPDATA", PathBuf::from(r"C:\L")),
            ("APPDATA", PathBuf::from(r"C:\R")),
            ("USERPROFILE", PathBuf::from(r"C:\U")),
            ("DOCUMENTS", PathBuf::from(r"C:\U\Docs")),
            ("DESKTOP", PathBuf::from(r"C:\U\Desktop")),
        ])
    }

    fn tool(id: &str) -> Tool {
        crate::manifest::load_all().unwrap().into_iter().find(|t| t.id == id).unwrap()
    }

    fn removed(plan: &[Action]) -> Vec<PathBuf> {
        plan.iter().filter_map(|a| if let Action::RemovePath { path } = a { Some(path.clone()) } else { None }).collect()
    }

    #[test]
    fn processos_e_desinstalador_vem_antes_de_qualquer_limpeza() {
        let plan = uninstall_plan(&tool("j-dash"), &vars(), UninstallOptions::default()).unwrap();
        assert!(matches!(plan[0], Action::KillProcessesUnder { .. }));
        assert!(matches!(plan[1], Action::RunUninstaller { .. }));
    }

    #[test]
    fn j_db_e_fechado_com_sair_antes_de_matar_o_processo() {
        let plan = uninstall_plan(&tool("j-db"), &vars(), UninstallOptions::default()).unwrap();
        assert_eq!(plan[0], Action::QuitApp { exe: PathBuf::from(r"C:\L\J-DB\j-db.exe"), args: vec!["--sair".into()] });
    }

    #[test]
    fn documentos_so_sao_apagados_quando_pedido() {
        let docs = PathBuf::from(r"C:\U\Docs\J-DASH");
        let keep = uninstall_plan(&tool("j-dash"), &vars(), UninstallOptions { purge_documents: false }).unwrap();
        let purge = uninstall_plan(&tool("j-dash"), &vars(), UninstallOptions { purge_documents: true }).unwrap();
        assert!(!removed(&keep).contains(&docs));
        assert!(removed(&purge).contains(&docs));
    }

    #[test]
    fn junção_e_removida_antes_das_pastas() {
        let plan = uninstall_plan(&tool("j-dash"), &vars(), UninstallOptions::default()).unwrap();
        let link = plan.iter().position(|a| matches!(a, Action::RemoveLink { .. })).unwrap();
        let first_dir = plan.iter().position(|a| matches!(a, Action::RemovePath { .. })).unwrap();
        assert!(link < first_dir);
    }

    #[test]
    fn j_git_sai_do_path_e_tem_cofre_e_dados_limpos() {
        let plan = uninstall_plan(&tool("j-git"), &vars(), UninstallOptions::default()).unwrap();
        assert!(plan.contains(&Action::RemovePathEntry { dir: PathBuf::from(r"C:\L\jGit") }));
        assert!(plan.contains(&Action::DeleteCredentials { pattern: "*.jgit".into() }));
        assert!(removed(&plan).contains(&PathBuf::from(r"C:\R\jGit")));
    }
}
