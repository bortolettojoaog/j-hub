//! Casos de uso do J-HUB (listar, instalar, desinstalar), compartilhados pela tela e pelo CLI.

use crate::executor::{self, StepReport};
use crate::manifest::{self, Tool};
use crate::paths::Vars;
use crate::plan::{self, UninstallOptions};
use crate::windows_system::{self, WindowsSystem};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentView {
    pub path: String,
    pub label: String,
}

/// Uma ferramenta como a tela mostra: caminhos já expandidos e situação atual.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub repo: String,
    pub install_dir: String,
    pub data_dirs: Vec<String>,
    pub documents: Vec<DocumentView>,
    pub installed_version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgress {
    pub tool_id: String,
    pub stage: Stage,
    pub message: String,
    pub percent: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Resolving,
    Downloading,
    Installing,
    Done,
    Skipped,
    Failed,
}

fn expand_or_raw(vars: &Vars, raw: &str) -> String {
    vars.expand(raw).map(|p| p.display().to_string()).unwrap_or_else(|_| raw.to_string())
}

fn view(tool: &Tool, vars: &Vars) -> ToolView {
    let install_dir = vars.expand(&tool.install.dir).unwrap_or_default();
    ToolView {
        id: tool.id.clone(),
        name: tool.name.clone(),
        description: tool.description.clone(),
        repo: tool.release.repo.clone(),
        install_dir: install_dir.display().to_string(),
        data_dirs: tool.data_dirs.iter().map(|d| expand_or_raw(vars, d)).collect(),
        documents: tool.documents.iter().map(|d| DocumentView { path: expand_or_raw(vars, &d.path), label: d.label.clone() }).collect(),
        installed_version: windows_system::installed_version(&tool.install.uninstall_key, &install_dir.join(&tool.install.exe)),
    }
}

pub fn list() -> Result<Vec<ToolView>, String> {
    let vars = Vars::from_system();
    Ok(manifest::load_all()?.iter().map(|t| view(t, &vars)).collect())
}

/// Ids vazios = todas as ferramentas. Id desconhecido é erro (evita achar que algo foi feito).
fn select(ids: &[String]) -> Result<Vec<Tool>, String> {
    let all = manifest::load_all()?;
    if ids.is_empty() {
        return Ok(all);
    }
    if let Some(unknown) = ids.iter().find(|id| !all.iter().any(|t| &t.id == *id)) {
        let known: Vec<&str> = all.iter().map(|t| t.id.as_str()).collect();
        return Err(format!("ferramenta desconhecida: {unknown} (disponíveis: {})", known.join(", ")));
    }
    Ok(all.into_iter().filter(|t| ids.contains(&t.id)).collect())
}

fn install_one(tool: &Tool, vars: &Vars, emit: &mut dyn FnMut(InstallProgress)) -> Result<(), String> {
    let mut send = |stage: Stage, message: String, percent: Option<u8>| emit(InstallProgress { tool_id: tool.id.clone(), stage, message, percent });
    let install_dir = vars.expand(&tool.install.dir)?;
    if let Some(v) = windows_system::installed_version(&tool.install.uninstall_key, &install_dir.join(&tool.install.exe)) {
        send(Stage::Skipped, format!("já instalado (v{v}); atualizações são feitas pelo J-DASH"), None);
        return Ok(());
    }
    send(Stage::Resolving, format!("buscando o último release de {}", tool.release.repo), None);
    let release = crate::github::latest_release(&tool.release.repo)?;
    let asset = release
        .find_asset(&tool.release.asset)
        .ok_or_else(|| format!("o release {} não tem um arquivo {}", release.tag_name, tool.release.asset))?;
    let dir = vars.expand(r"%TEMP%\j-hub")?;
    let setup = crate::github::download(asset, &dir, |pct| send(Stage::Downloading, format!("baixando {}", asset.name), Some(pct)))?;
    send(Stage::Installing, format!("instalando {}", release.tag_name), None);
    let status = windows_system::hidden(&setup.to_string_lossy()).arg("/S").status().map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&setup);
    let status = status?;
    if !status.success() {
        return Err(format!("o instalador saiu com {status}"));
    }
    send(Stage::Done, format!("instalado {}", release.tag_name), None);
    Ok(())
}

/// Instala as ferramentas selecionadas, uma por vez. Devolve quantas falharam.
pub fn install(ids: &[String], emit: &mut dyn FnMut(InstallProgress)) -> Result<usize, String> {
    let vars = Vars::from_system();
    let mut failures = 0;
    for tool in select(ids)? {
        if let Err(e) = install_one(&tool, &vars, emit) {
            failures += 1;
            emit(InstallProgress { tool_id: tool.id.clone(), stage: Stage::Failed, message: e, percent: None });
        }
    }
    Ok(failures)
}

pub fn uninstall(ids: &[String], opts: UninstallOptions, dry_run: bool, on_step: &mut dyn FnMut(&StepReport)) -> Result<Vec<StepReport>, String> {
    let vars = Vars::from_system();
    let roots = vars.roots();
    let mut report = Vec::new();
    for tool in select(ids)? {
        let actions = plan::uninstall_plan(&tool, &vars, opts)?;
        report.extend(executor::execute(&tool.id, &actions, &WindowsSystem, &roots, dry_run, &mut *on_step));
    }
    Ok(report)
}
