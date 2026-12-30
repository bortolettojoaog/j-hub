// Sem console no release; o modo CLI se anexa ao console de quem chamou.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use j_hub_lib::StartupMode;

/// Chamado pelo desinstalador NSIS: abre a tela "O que desinstalar?" em vez do app normal.
const UNINSTALL_WIZARD_ARG: &str = "--uninstall-wizard";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some(UNINSTALL_WIZARD_ARG) {
        return j_hub_lib::run(StartupMode::UninstallWizard);
    }
    if j_hub_lib::cli::is_cli(&args) {
        std::process::exit(j_hub_lib::cli::run(&args));
    }
    j_hub_lib::run(StartupMode::Normal)
}
