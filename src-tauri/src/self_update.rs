//! Atualização do próprio J-HUB pelo último GitHub Release (as ferramentas continuam sendo atualizadas
//! pelo J-DASH). O setup novo roda em modo passivo com `/UPDATE` (mantém os dados e pula a tela
//! "O que desinstalar?") e `/R` (reabre o J-HUB no fim).

use crate::github;
use serde::Serialize;

const REPO: &str = "bortolettojoaog/j-hub";
const ASSET: &str = "J-HUB_*_x64-setup.exe";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfUpdate {
    pub current: String,
    pub latest: Option<String>,
    pub available: bool,
}

fn parts(v: &str) -> Option<Vec<u64>> {
    v.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect()
}

/// `latest` é maior que `current`? Versão fora do formato nunca é considerada nova.
pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!((parts(latest), parts(current)), (Some(l), Some(c)) if l > c)
}

pub fn check() -> Result<SelfUpdate, String> {
    let release = github::latest_release(REPO)?;
    let latest = release.tag_name.trim_start_matches('v').to_string();
    Ok(SelfUpdate { current: CURRENT.into(), available: is_newer(&latest, CURRENT), latest: Some(latest) })
}

/// Baixa o setup novo e o dispara; quem chama precisa fechar o J-HUB em seguida.
pub fn apply(on_progress: impl FnMut(u8)) -> Result<(), String> {
    let release = github::latest_release(REPO)?;
    let asset = release.find_asset(ASSET).ok_or_else(|| format!("o release {} não tem o setup do J-HUB", release.tag_name))?;
    let setup = github::download(asset, &std::env::temp_dir().join("j-hub"), on_progress)?;
    crate::windows_system::hidden(&setup.to_string_lossy())
        .args(["/P", "/UPDATE", "/R"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("não consegui abrir o instalador: {e}"))
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn compara_numericamente_e_nao_como_texto() {
        assert!(is_newer("0.1.10", "0.1.9"));
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.0.9", "0.1.0"));
    }

    #[test]
    fn versao_fora_do_formato_nao_e_nova() {
        assert!(!is_newer("latest", "0.1.0"));
        assert!(!is_newer("0.2.0-beta", "0.1.0"));
    }
}
