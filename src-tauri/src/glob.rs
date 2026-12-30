//! Casamento de padrões com `*` (sem diferenciar maiúsculas), usado em nomes de asset e de credencial.

pub fn matches(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let (mut pi, mut ti) = (0, 0);
    let (mut star, mut mark) = (None, 0);
    while ti < t.len() {
        if pi < p.len() && p[pi] != '*' && p[pi] == t[ti] {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|&c| c == '*')
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn casa_sufixo_do_service_do_keyring() {
        assert!(matches("*.j-dash", "jira-token.j-dash"));
        assert!(matches("*.jgit", "credential:abc:secret.jgit"));
        assert!(!matches("*.jgit", "credential:abc:secret.jgit.backup"));
    }

    #[test]
    fn padrao_sem_asterisco_exige_igualdade() {
        assert!(matches("J-DB", "j-db"));
        assert!(!matches("J-DB", "J-DB-extra"));
    }

    #[test]
    fn casa_nome_de_instalador_com_versao() {
        assert!(matches("J-DASH_*_x64-setup.exe", "J-DASH_0.1.15_x64-setup.exe"));
        assert!(!matches("J-DASH_*_x64-setup.exe", "J-DASH_0.1.15_x64_en-US.msi"));
    }
}
