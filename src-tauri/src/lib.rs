pub mod cli;
mod edits;
mod executor;
mod git_credential;
mod github;
mod glob;
mod hub;
mod manifest;
mod paths;
mod plan;
mod self_uninstall;
mod self_update;
mod windows_system;

use executor::StepReport;
use hub::{InstallProgress, ToolView};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

/// Como o app abriu: normal, ou como a tela "O que desinstalar?" chamada pelo desinstalador NSIS.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupMode {
    Normal,
    UninstallWizard,
}

/// Código de saída lido pelo gancho do NSIS: 0 segue com a desinstalação, 1 cancela.
const WIZARD_CANCELLED: i32 = 1;

fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> impl std::future::Future<Output = Result<T, String>> {
    async move { tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())? }
}

#[tauri::command]
async fn list_tools() -> Result<Vec<ToolView>, String> {
    blocking(hub::list).await
}

/// Progresso vai pelo evento `install-progress`; devolve quantas ferramentas falharam.
#[tauri::command]
async fn install_tools(app: AppHandle, ids: Vec<String>) -> Result<usize, String> {
    blocking(move || hub::install(&ids, &mut |p: InstallProgress| { let _ = app.emit("install-progress", p); })).await
}

/// Cada passo vai pelo evento `uninstall-step`; com `dry_run` nada é apagado.
#[tauri::command]
async fn uninstall_tools(app: AppHandle, ids: Vec<String>, purge_documents: bool, dry_run: bool) -> Result<Vec<StepReport>, String> {
    blocking(move || {
        let opts = plan::UninstallOptions { purge_documents };
        hub::uninstall(&ids, opts, dry_run, &mut |s: &StepReport| { let _ = app.emit("uninstall-step", s); })
    })
    .await
}

/// Origem do acesso (variável, credencial do Git ou nenhum) e a conta, conferida no GitHub.
#[tauri::command]
async fn token_status() -> Result<github::TokenStatus, String> {
    blocking(|| Ok(github::token_status())).await
}

/// "Entrar com o GitHub": o Git Credential Manager abre o login no navegador; devolve a conta.
#[tauri::command]
async fn login_with_git() -> Result<String, String> {
    blocking(github::login_with_git).await
}

/// Valida no GitHub e grava `GITHUB_TOKEN` nas variáveis de ambiente do usuário; devolve o login.
#[tauri::command]
async fn save_token(token: String) -> Result<String, String> {
    blocking(move || github::save_token(&token)).await
}

#[tauri::command]
fn forget_token() -> Result<(), String> {
    github::forget_token()
}

/// O J-HUB foi instalado pelo setup (e portanto pode se desinstalar)?
#[tauri::command]
fn self_uninstall_available() -> bool {
    self_uninstall::detect().is_some()
}

/// Agenda a remoção do próprio J-HUB e fecha o app para o desinstalador poder apagar a pasta.
#[tauri::command]
fn uninstall_self(app: AppHandle) -> Result<(), String> {
    self_uninstall::schedule()?;
    app.exit(0);
    Ok(())
}

/// Abre a página de criação de token já com o escopo `repo` marcado.
#[tauri::command]
fn open_new_token_page() -> Result<(), String> {
    windows_system::hidden("explorer").arg(github::NEW_TOKEN_URL).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn startup_mode(mode: tauri::State<StartupMode>) -> StartupMode {
    *mode
}

/// Fim da tela "O que desinstalar?": devolve ao desinstalador NSIS se ele segue (0) ou cancela (1).
#[tauri::command]
fn finish_wizard(app: AppHandle, cancelled: bool) {
    app.exit(if cancelled { WIZARD_CANCELLED } else { 0 });
}

/// Versão instalada do J-HUB e se há uma mais nova no GitHub.
#[tauri::command]
async fn check_self_update() -> Result<self_update::SelfUpdate, String> {
    blocking(self_update::check).await
}

/// Baixa o setup novo (progresso no evento `self-update-progress`), dispara em modo passivo e fecha o app.
#[tauri::command]
async fn apply_self_update(app: AppHandle) -> Result<(), String> {
    let emitter = app.clone();
    blocking(move || self_update::apply(|pct| { let _ = emitter.emit("self-update-progress", pct); })).await?;
    app.exit(0);
    Ok(())
}

pub fn run(mode: StartupMode) {
    tauri::Builder::default()
        .manage(mode)
        .on_window_event(|window, event| {
            // fechar a janela da tela de desinstalação no X = cancelar a desinstalação
            if let WindowEvent::CloseRequested { .. } = event
                && *window.state::<StartupMode>() == StartupMode::UninstallWizard
            {
                window.app_handle().exit(WIZARD_CANCELLED);
            }
        })
        .invoke_handler(tauri::generate_handler![
            startup_mode,
            finish_wizard,
            check_self_update,
            apply_self_update,
            list_tools,
            install_tools,
            uninstall_tools,
            token_status,
            login_with_git,
            save_token,
            forget_token,
            open_new_token_page,
            self_uninstall_available,
            uninstall_self
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o J-HUB");
}
