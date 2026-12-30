// Sem console no release; o modo CLI se anexa ao console de quem chamou.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if j_hub_lib::cli::is_cli(&args) {
        std::process::exit(j_hub_lib::cli::run(&args));
    }
    j_hub_lib::run()
}
