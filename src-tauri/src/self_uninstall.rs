//! Desinstalar o próprio J-HUB. Um app não apaga a pasta de onde está rodando, então a remoção é agendada:
//! um PowerShell separado espera o J-HUB fechar, roda o desinstalador NSIS e apaga o que ele deixa
//! (dados do app, WebView, downloads temporários e atalhos). `GITHUB_TOKEN` e a credencial do Git ficam:
//! são compartilhados com outras ferramentas.

use crate::paths::{Vars, is_safe_to_remove};
use crate::windows_system::{self, hidden};
use std::path::{Path, PathBuf};

const UNINSTALL_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\J-HUB";
const IDENTIFIER: &str = "br.com.xmobots.jhub";

#[derive(Debug, Clone, PartialEq)]
pub struct SelfInstall {
    pub uninstaller: PathBuf,
    pub install_dir: PathBuf,
}

/// J-HUB instalado pelo setup (um build de desenvolvimento não tem desinstalador registrado).
pub fn detect() -> Option<SelfInstall> {
    let (_, command) = windows_system::reg_read(UNINSTALL_KEY, "UninstallString")?;
    let uninstaller = PathBuf::from(command.trim().trim_matches('"'));
    let install_dir = uninstaller.parent()?.to_path_buf();
    uninstaller.exists().then_some(SelfInstall { uninstaller, install_dir })
}

/// O que o desinstalador NSIS deixa para trás e o J-HUB apaga depois dele.
pub fn leftovers(vars: &Vars, install_dir: &Path) -> Vec<PathBuf> {
    let mut paths = vec![install_dir.to_path_buf()];
    for raw in [
        format!(r"%APPDATA%\{IDENTIFIER}"),
        format!(r"%LOCALAPPDATA%\{IDENTIFIER}"),
        r"%TEMP%\j-hub".to_string(),
        r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\J-HUB.lnk".to_string(),
        r"%DESKTOP%\J-HUB.lnk".to_string(),
    ] {
        if let Ok(p) = vars.expand(&raw) {
            paths.push(p);
        }
    }
    let roots = vars.roots();
    paths.into_iter().filter(|p| is_safe_to_remove(p, &roots)).collect()
}

fn ps_quote(p: &Path) -> String {
    format!("'{}'", p.display().to_string().replace('\'', "''"))
}

pub fn script(pid: u32, install: &SelfInstall, leftovers: &[PathBuf]) -> String {
    let list = leftovers.iter().map(|p| ps_quote(p)).collect::<Vec<_>>().join(", ");
    // `_?=` faz o NSIS rodar no lugar e esperar; precisa ser o último argumento, sem aspas.
    let args = format!("'/S _?={}'", install.install_dir.display().to_string().replace('\'', "''"));
    format!(
        "$ErrorActionPreference = 'SilentlyContinue'\r\n\
         Wait-Process -Id {pid} -Timeout 120\r\n\
         Start-Process -FilePath {uninstaller} -ArgumentList {args} -Wait\r\n\
         Start-Sleep -Milliseconds 500\r\n\
         foreach ($p in @({list})) {{ if (Test-Path -LiteralPath $p) {{ Remove-Item -LiteralPath $p -Recurse -Force }} }}\r\n\
         Remove-Item -LiteralPath $PSCommandPath -Force\r\n",
        uninstaller = ps_quote(&install.uninstaller),
    )
}

/// Agenda a remoção; quem chama precisa fechar o J-HUB logo em seguida.
pub fn schedule() -> Result<(), String> {
    let install = detect().ok_or("o J-HUB não foi instalado pelo setup (build de desenvolvimento?); nada a desinstalar")?;
    let vars = Vars::from_system();
    let body = script(std::process::id(), &install, &leftovers(&vars, &install.install_dir));
    let file = std::env::temp_dir().join("j-hub-remover.ps1");
    // BOM UTF-8: o Windows PowerShell 5.1 lê o script como ANSI sem ele (caminhos com acento)
    std::fs::write(&file, [&[0xEF, 0xBB, 0xBF][..], body.as_bytes()].concat()).map_err(|e| e.to_string())?;
    hidden("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&file)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("não consegui agendar a remoção: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        Vars::new([
            ("LOCALAPPDATA", PathBuf::from(r"C:\Users\Zé\AppData\Local")),
            ("APPDATA", PathBuf::from(r"C:\Users\Zé\AppData\Roaming")),
            ("TEMP", PathBuf::from(r"C:\Users\Zé\AppData\Local\Temp")),
            ("DESKTOP", PathBuf::from(r"C:\Users\Zé\Desktop")),
        ])
    }

    fn install() -> SelfInstall {
        SelfInstall {
            uninstaller: PathBuf::from(r"C:\Users\Zé\AppData\Local\J-HUB\uninstall.exe"),
            install_dir: PathBuf::from(r"C:\Users\Zé\AppData\Local\J-HUB"),
        }
    }

    #[test]
    fn apaga_pasta_dados_webview_downloads_e_atalhos() {
        let paths = leftovers(&vars(), &install().install_dir);
        assert!(paths.contains(&PathBuf::from(r"C:\Users\Zé\AppData\Local\J-HUB")));
        assert!(paths.contains(&PathBuf::from(r"C:\Users\Zé\AppData\Roaming\br.com.xmobots.jhub")));
        assert!(paths.contains(&PathBuf::from(r"C:\Users\Zé\AppData\Local\br.com.xmobots.jhub")));
        assert!(paths.contains(&PathBuf::from(r"C:\Users\Zé\Desktop\J-HUB.lnk")));
    }

    #[test]
    fn pasta_fora_das_raizes_do_usuario_nunca_entra() {
        assert!(!leftovers(&vars(), Path::new(r"C:\Program Files\J-HUB")).contains(&PathBuf::from(r"C:\Program Files\J-HUB")));
    }

    #[test]
    fn script_espera_o_app_roda_o_nsis_no_lugar_e_escapa_aspas() {
        let mut inst = install();
        inst.install_dir = PathBuf::from(r"C:\Users\D'Ávila\AppData\Local\J-HUB");
        let s = script(4242, &inst, &[PathBuf::from(r"C:\Users\D'Ávila\AppData\Roaming\br.com.xmobots.jhub")]);
        assert!(s.contains("Wait-Process -Id 4242"));
        assert!(s.contains(r"-ArgumentList '/S _?=C:\Users\D''Ávila\AppData\Local\J-HUB' -Wait"));
        assert!(s.contains(r"'C:\Users\D''Ávila\AppData\Roaming\br.com.xmobots.jhub'"));
    }
}
