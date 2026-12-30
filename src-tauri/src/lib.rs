pub mod cli;
mod edits;
mod executor;
mod github;
mod glob;
mod hub;
mod manifest;
mod paths;
mod plan;
mod windows_system;

use executor::StepReport;
use hub::{InstallProgress, ToolView};
use tauri::{AppHandle, Emitter};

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

#[tauri::command]
fn token_status() -> github::TokenStatus {
    github::token_status()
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

/// Abre a página de criação de token já com o escopo `repo` marcado.
#[tauri::command]
fn open_new_token_page() -> Result<(), String> {
    windows_system::hidden("explorer").arg(github::NEW_TOKEN_URL).spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_tools,
            install_tools,
            uninstall_tools,
            token_status,
            save_token,
            forget_token,
            open_new_token_page
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o J-HUB");
}
