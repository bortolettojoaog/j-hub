//! Último release de um repositório no GitHub, download do instalador e o token de acesso.
//! Os repositórios das ferramentas podem ser privados: o token fica na variável de ambiente do usuário
//! (`GITHUB_TOKEN`), que o J-DASH e outras ferramentas também leem.

use crate::windows_system::{self, UserEnv};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const TOKEN_VARS: [&str; 2] = ["GITHUB_TOKEN", "GH_TOKEN"];
const USER_AGENT: &str = concat!("j-hub/", env!("CARGO_PKG_VERSION"));
pub const NEW_TOKEN_URL: &str = "https://github.com/settings/tokens/new?scopes=repo&description=J-HUB";

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Asset {
    pub name: String,
    /// URL da API do asset; com `Accept: application/octet-stream` funciona também em repositório privado
    pub url: String,
    pub size: u64,
}

impl ReleaseInfo {
    pub fn find_asset(&self, pattern: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| crate::glob::matches(pattern, &a.name))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenStatus {
    /// variável de onde o token veio (`GITHUB_TOKEN` ou `GH_TOKEN`)
    pub source: Option<String>,
}

/// O registro vem antes do ambiente do processo: um token salvo agora vale sem reabrir o app.
fn find_token() -> Option<(String, String)> {
    let non_empty = |v: String| Some(v).filter(|v| !v.trim().is_empty());
    TOKEN_VARS
        .iter()
        .find_map(|k| UserEnv::get(k).and_then(non_empty).map(|v| (k.to_string(), v)))
        .or_else(|| TOKEN_VARS.iter().find_map(|k| std::env::var(k).ok().and_then(non_empty).map(|v| (k.to_string(), v))))
}

pub fn token() -> Option<String> {
    find_token().map(|(_, v)| v)
}

pub fn token_status() -> TokenStatus {
    TokenStatus { source: find_token().map(|(k, _)| k) }
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder().user_agent(USER_AGENT).build().map_err(|e| e.to_string())
}

/// Confere o token no GitHub e devolve o login. Token clássico sem o escopo `repo` não lê repositório privado.
pub fn validate_token(value: &str) -> Result<String, String> {
    let resp = client()?
        .get("https://api.github.com/user")
        .bearer_auth(value)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("não consegui falar com o GitHub: {e}"))?;
    if resp.status().as_u16() == 401 {
        return Err("o GitHub recusou o token (inválido ou expirado)".into());
    }
    if !resp.status().is_success() {
        return Err(format!("o GitHub respondeu {}", resp.status()));
    }
    let scopes = resp.headers().get("x-oauth-scopes").and_then(|v| v.to_str().ok()).map(str::to_string);
    if let Some(scopes) = scopes
        && !scopes.split(',').any(|s| s.trim() == "repo")
    {
        return Err(format!("o token não tem o escopo `repo` (tem: {}); sem ele os repositórios privados não abrem", scopes.trim()));
    }
    let user: serde_json::Value = resp.json().map_err(|e| e.to_string())?;
    Ok(user["login"].as_str().unwrap_or("?").to_string())
}

/// Valida e grava `GITHUB_TOKEN` nas variáveis de ambiente do usuário. Devolve o login.
pub fn save_token(value: &str) -> Result<String, String> {
    let value = value.trim();
    let login = validate_token(value)?;
    UserEnv::set("GITHUB_TOKEN", value)?;
    windows_system::broadcast_environment_change();
    Ok(login)
}

pub fn forget_token() -> Result<(), String> {
    UserEnv::delete("GITHUB_TOKEN")?;
    windows_system::broadcast_environment_change();
    Ok(())
}

fn authorized(req: reqwest::blocking::RequestBuilder) -> reqwest::blocking::RequestBuilder {
    match token() {
        Some(t) => req.bearer_auth(t),
        None => req,
    }
}

pub fn latest_release(repo: &str) -> Result<ReleaseInfo, String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let resp = authorized(client()?.get(url).header("Accept", "application/vnd.github+json")).send().map_err(|e| e.to_string())?;
    match resp.status().as_u16() {
        200 => resp.json().map_err(|e| e.to_string()),
        404 if token().is_none() => Err(format!("{repo}: repositório privado ou sem release; configure o GITHUB_TOKEN")),
        404 => Err(format!("{repo}: nenhum release publicado (ou o token não tem acesso ao repositório)")),
        401 | 403 => Err(format!("{repo}: token do GitHub recusado ({})", resp.status())),
        code => Err(format!("{repo}: GitHub respondeu {code}")),
    }
}

/// Baixa o asset para `dir`, avisando o progresso (0..=100).
pub fn download(asset: &Asset, dir: &Path, mut on_progress: impl FnMut(u8)) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let target = dir.join(&asset.name);
    let mut resp = authorized(client()?.get(&asset.url).header("Accept", "application/octet-stream"))
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?;
    let total = resp.content_length().unwrap_or(asset.size).max(1);
    let mut file = File::create(&target).map_err(|e| e.to_string())?;
    let (mut buf, mut done, mut last) = (vec![0u8; 256 * 1024], 0u64, 0u8);
    loop {
        let n = resp.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        let pct = ((done * 100) / total).min(100) as u8;
        if pct != last {
            last = pct;
            on_progress(pct);
        }
    }
    Ok(target)
}
