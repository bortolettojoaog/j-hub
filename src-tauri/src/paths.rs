//! Expansão de `%VAR%` nos manifestos e a trava que impede apagar pastas raiz por engano.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

/// Variáveis disponíveis nos manifestos. Injetadas para que o plano seja testável sem o Windows real.
#[derive(Debug, Clone, Default)]
pub struct Vars(HashMap<String, PathBuf>);

impl Vars {
    pub fn new(pairs: impl IntoIterator<Item = (&'static str, PathBuf)>) -> Self {
        Self(pairs.into_iter().map(|(k, v)| (k.to_uppercase(), v)).collect())
    }

    /// Variáveis do usuário atual. Documentos e Área de Trabalho vêm das pastas conhecidas
    /// (respeitam redirecionamento para o OneDrive).
    pub fn from_system() -> Self {
        let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
        let candidates = [
            ("LOCALAPPDATA", env("LOCALAPPDATA").or_else(dirs::data_local_dir)),
            ("APPDATA", env("APPDATA").or_else(dirs::data_dir)),
            ("USERPROFILE", env("USERPROFILE").or_else(dirs::home_dir)),
            ("DOCUMENTS", dirs::document_dir()),
            ("DESKTOP", dirs::desktop_dir()),
            ("TEMP", Some(std::env::temp_dir())),
        ];
        Self::new(candidates.into_iter().filter_map(|(k, v)| v.map(|v| (k, v))))
    }

    /// Pastas dentro das quais o j-hub pode apagar algo (nunca a raiz em si).
    pub fn roots(&self) -> Vec<PathBuf> {
        self.0.values().cloned().collect()
    }

    pub fn expand(&self, raw: &str) -> Result<PathBuf, String> {
        let mut out = String::new();
        let mut rest = raw;
        while let Some(start) = rest.find('%') {
            out.push_str(&rest[..start]);
            let after = &rest[start + 1..];
            let end = after.find('%').ok_or_else(|| format!("'%' sem fechamento em {raw}"))?;
            let name = &after[..end];
            let value = self.0.get(&name.to_uppercase()).ok_or_else(|| format!("variável %{name}% desconhecida em {raw}"))?;
            out.push_str(&value.to_string_lossy());
            rest = &after[end + 1..];
        }
        out.push_str(rest);
        Ok(PathBuf::from(out))
    }
}

fn normalized(p: &Path) -> Vec<String> {
    p.components()
        .filter(|c| !matches!(c, Component::CurDir))
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}

/// `path` está estritamente dentro de alguma raiz conhecida e não usa `..`.
pub fn is_safe_to_remove(path: &Path, roots: &[PathBuf]) -> bool {
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return false;
    }
    let target = normalized(path);
    roots.iter().any(|root| {
        let root = normalized(root);
        !root.is_empty() && target.len() > root.len() && target.starts_with(&root)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        Vars::new([("APPDATA", PathBuf::from(r"C:\Users\u\AppData\Roaming")), ("DOCUMENTS", PathBuf::from(r"D:\Docs"))])
    }

    #[test]
    fn expande_variaveis_sem_diferenciar_maiusculas() {
        assert_eq!(vars().expand(r"%appdata%\jGit").unwrap(), PathBuf::from(r"C:\Users\u\AppData\Roaming\jGit"));
        assert_eq!(vars().expand(r"%DOCUMENTS%\J-DASH").unwrap(), PathBuf::from(r"D:\Docs\J-DASH"));
    }

    #[test]
    fn variavel_desconhecida_e_erro_e_nao_caminho_literal() {
        assert!(vars().expand(r"%PROGRAMFILES%\x").is_err());
        assert!(vars().expand(r"%APPDATA\x").is_err());
    }

    #[test]
    fn so_permite_apagar_dentro_de_uma_raiz() {
        let roots = vars().roots();
        assert!(is_safe_to_remove(Path::new(r"C:\Users\u\AppData\Roaming\jGit"), &roots));
        assert!(is_safe_to_remove(Path::new(r"c:\users\U\appdata\roaming\jGit"), &roots));
        assert!(!is_safe_to_remove(Path::new(r"C:\Users\u\AppData\Roaming"), &roots));
        assert!(!is_safe_to_remove(Path::new(r"C:\Windows\System32"), &roots));
        assert!(!is_safe_to_remove(Path::new(r"C:\Users\u\AppData\Roaming\..\..\x"), &roots));
    }
}
