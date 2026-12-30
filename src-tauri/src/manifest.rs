//! Manifesto de ferramenta (`tools/*.json`): o que instalar e tudo o que a ferramenta deixa no Windows.

use serde::Deserialize;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/tools.rs"));
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tool {
    #[serde(rename = "$schema", default)]
    pub schema: Option<String>,
    pub id: String,
    pub name: String,
    pub description: String,
    pub release: Release,
    pub install: Install,
    #[serde(default)]
    pub data_dirs: Vec<String>,
    #[serde(default)]
    pub documents: Vec<Document>,
    #[serde(default)]
    pub cleanup: Cleanup,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Release {
    /// `dono/repositorio` no GitHub
    pub repo: String,
    /// padrão (com `*`) do nome do instalador NSIS no release
    pub asset: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Install {
    pub dir: String,
    pub exe: String,
    /// subchave em `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall`
    pub uninstall_key: String,
    /// argumentos que fecham o app de forma limpa antes de matar o processo (ex.: `--sair` do J-DB)
    #[serde(default)]
    pub quit_args: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub path: String,
    pub label: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cleanup {
    #[serde(default)]
    pub credentials: Vec<String>,
    #[serde(default)]
    pub registry: Vec<RegistryEntry>,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub path_entries: Vec<String>,
    #[serde(default)]
    pub marked_lines: Vec<MarkedLines>,
    #[serde(default)]
    pub links: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RegistryEntry {
    pub key: String,
    /// sem `value`, a chave inteira é apagada
    pub value: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MarkedLines {
    pub file: String,
    pub marker: String,
}

/// Chaves que nunca podem ser apagadas inteiras, só valores dentro delas.
const PROTECTED_KEY_SUFFIXES: &[&str] = &[r"\run", r"\runonce", r"\uninstall", r"\currentversion", r"\environment", r"\software"];

impl Tool {
    pub fn parse(json: &str) -> Result<Self, String> {
        let tool: Tool = serde_json::from_str(json).map_err(|e| e.to_string())?;
        tool.validate()?;
        Ok(tool)
    }

    fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || !self.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            return Err(format!("id inválido: {:?}", self.id));
        }
        if self.release.repo.split('/').filter(|s| !s.is_empty()).count() != 2 {
            return Err(format!("{}: release.repo deve ser dono/repositorio", self.id));
        }
        if self.cleanup.credentials.iter().any(|p| p.trim_matches('*').is_empty()) {
            return Err(format!("{}: padrão de credencial genérico demais", self.id));
        }
        for entry in &self.cleanup.registry {
            validate_registry(&self.id, entry)?;
        }
        Ok(())
    }
}

fn validate_registry(id: &str, entry: &RegistryEntry) -> Result<(), String> {
    let key = entry.key.to_lowercase();
    if !key.starts_with(r"hkcu\") {
        return Err(format!("{id}: só chaves de HKCU podem ser limpas ({})", entry.key));
    }
    let whole_key = entry.value.is_none();
    let depth = key.split('\\').filter(|s| !s.is_empty()).count();
    if whole_key && (depth < 4 || PROTECTED_KEY_SUFFIXES.iter().any(|s| key.trim_end_matches('\\').ends_with(s))) {
        return Err(format!("{id}: a chave {} não pode ser apagada inteira; informe um value", entry.key));
    }
    Ok(())
}

/// Manifestos embutidos no binário, em ordem de nome de arquivo.
pub fn load_all() -> Result<Vec<Tool>, String> {
    let tools = embedded::EMBEDDED
        .iter()
        .map(|(file, json)| Tool::parse(json).map_err(|e| format!("tools/{file}: {e}")))
        .collect::<Result<Vec<_>, _>>()?;
    let mut ids: Vec<&str> = tools.iter().map(|t| t.id.as_str()).collect();
    ids.sort();
    if ids.windows(2).any(|w| w[0] == w[1]) {
        return Err("há dois manifestos com o mesmo id".into());
    }
    Ok(tools)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"{
        "id": "x", "name": "X", "description": "d",
        "release": { "repo": "dono/x", "asset": "X_*_x64-setup.exe" },
        "install": { "dir": "%LOCALAPPDATA%\\X", "exe": "x.exe", "uninstallKey": "X" }
    }"#;

    #[test]
    fn manifestos_do_repositorio_sao_validos() {
        let tools = load_all().unwrap();
        let ids: Vec<&str> = tools.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["j-dash", "j-db", "j-git"]);
    }

    #[test]
    fn manifesto_minimo_tem_listas_vazias() {
        let tool = Tool::parse(MINIMAL).unwrap();
        assert!(tool.data_dirs.is_empty() && tool.cleanup.credentials.is_empty());
    }

    #[test]
    fn campo_desconhecido_e_rejeitado() {
        let json = MINIMAL.replace(r#""name": "X""#, r#""name": "X", "nome": "y""#);
        assert!(Tool::parse(&json).is_err());
    }

    #[test]
    fn credencial_generica_e_rejeitada() {
        let json = MINIMAL.replace(r#""release""#, r#""cleanup": { "credentials": ["*"] }, "release""#);
        assert!(Tool::parse(&json).is_err());
    }

    #[test]
    fn chave_de_registro_protegida_ou_fora_do_hkcu_e_rejeitada() {
        let entry = |key: &str, value: Option<&str>| RegistryEntry { key: key.into(), value: value.map(Into::into) };
        let run = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        assert!(validate_registry("x", &entry(run, None)).is_err());
        assert!(validate_registry("x", &entry(run, Some("J-DASH"))).is_ok());
        assert!(validate_registry("x", &entry(r"HKCU\Software", None)).is_err());
        assert!(validate_registry("x", &entry(r"HKLM\Software\com\J-DASH", None)).is_err());
        assert!(validate_registry("x", &entry(r"HKCU\Software\com\J-DASH", None)).is_ok());
    }
}
